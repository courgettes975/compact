//! Façade unique « une opération = un appel » pour les interfaces (CLI, GUI).
//! Choisit le moteur selon le format détecté et renvoie du JSON uniforme.
//! Aucune logique de sécurité ici : elle vit dans les moteurs.
//! Mots de passe : `Option<&Secret>` ; jamais copiés dans le JSON ni dans les messages.

use crate::secret::non_empty;
use crate::tar_engine::{self, Codec};
use crate::zip_repair::Status;
use crate::{detect, sevenz, volumes, zip_engine, zip_repair, Error, Format, Limits, Result, Secret};
use serde_json::{json, Value};
use std::path::{Path, PathBuf};

fn js<T: serde::Serialize>(v: &T) -> Value {
    serde_json::to_value(v).unwrap_or(Value::Null)
}

fn is_pw(e: &Error) -> bool {
    matches!(e, Error::PasswordRequired | Error::WrongPassword)
}

/// Liste : [{name,size,is_dir,...}]. ZIP : noms visibles sans mot de passe ; 7z à en-tête chiffré : mot de passe requis.
fn list_inner(path: &Path, pw: Option<&Secret>) -> Result<Value> {
    Ok(match detect(path)? {
        Format::Zip => js(&zip_engine::list(path)?),
        Format::SevenZ => js(&sevenz::list(path, pw)?),
        Format::Tar | Format::Gzip | Format::Xz => js(&tar_engine::list(path)?),
        _ => return Err(Error::Archive("format non géré pour la liste".into())),
    })
}

/// Test d'intégrité : {ok, entries, failed:[[nom,erreur]]}.
fn test_inner(path: &Path, l: &Limits, pw: Option<&Secret>) -> Result<Value> {
    Ok(match detect(path)? {
        Format::Zip => {
            let t = zip_engine::test(path, l, pw)?;
            json!({"ok": t.failed.is_empty(), "entries": t.entries, "failed": t.failed})
        }
        Format::SevenZ => {
            let t = sevenz::test(path, l, pw)?;
            let failed: Vec<(String, String)> = t.error.iter().map(|e| ("(archive)".to_string(), e.clone())).collect();
            json!({"ok": t.ok, "entries": t.files_read, "failed": failed})
        }
        Format::Tar | Format::Gzip | Format::Xz => {
            let t = tar_engine::test(path, l)?;
            json!({"ok": t.failed.is_empty(), "entries": t.entries, "failed": t.failed})
        }
        _ => return Err(Error::Archive("format non géré pour le test".into())),
    })
}

fn pw_result(format: &str, e: &Error) -> Value {
    let (overall, msg) = match e {
        Error::PasswordRequired => ("PasswordRequired", "mot de passe requis pour lire cette archive"),
        _ => ("WrongPassword", "mot de passe incorrect"),
    };
    json!({"format": format, "overall": overall, "intact": false, "repairable": false, "issues": [msg], "files": []})
}

/// Diagnostic sans écriture : {format, overall, intact, repairable, issues[], files[]}.
/// Mot de passe absent/incorrect = RÉSULTAT (`overall` = PasswordRequired / WrongPassword), pas une erreur.
fn diagnose_inner(path: &Path, l: &Limits, pw: Option<&Secret>) -> Result<Value> {
    match detect(path) {
        Ok(Format::SevenZ) => match sevenz::diagnose(path, l, pw) {
            Ok(d) => {
                let mut v = js(&d);
                v["format"] = json!("SevenZ");
                v["intact"] = json!(d.overall == Status::Intact);
                v["repairable"] = json!(false);
                Ok(v)
            }
            Err(e) if is_pw(&e) => Ok(pw_result("SevenZ", &e)),
            Err(e) => Err(e),
        },
        Ok(f @ (Format::Tar | Format::Gzip | Format::Xz)) => {
            let t = tar_engine::test(path, l)?;
            let bad = !t.failed.is_empty();
            let issues: Vec<String> = t.failed.iter().map(|(n, e)| format!("{n} : {e}")).collect();
            Ok(json!({"format": format!("{f:?}"), "overall": if bad {"Corrupted"} else {"Intact"},
                      "intact": !bad, "repairable": false, "issues": issues, "files": []}))
        }
        // ZIP, ou signature de tête absente : le diagnostic ZIP sait reconstruire.
        Ok(Format::Zip) | Err(Error::UnknownFormat) => {
            if zip_engine::has_encrypted(path).unwrap_or(false) {
                // Contenu chiffré : le diagnostic se fait par déchiffrement + CRC (pas de reconstruction).
                return Ok(match zip_engine::test(path, l, pw) {
                    Ok(t) if t.failed.is_empty() => json!({"format": "Zip", "overall": "Intact", "intact": true,
                        "repairable": false, "issues": [], "files": []}),
                    Ok(t) => json!({"format": "Zip", "overall": "Corrupted", "intact": false, "repairable": false,
                        "issues": t.failed.iter().map(|(n, e)| format!("{n} : {e}")).collect::<Vec<_>>(), "files": []}),
                    Err(e) if is_pw(&e) => pw_result("Zip", &e),
                    Err(e) => return Err(e),
                });
            }
            let d = zip_repair::diagnose(path, l)?;
            let mut v = js(&d);
            v["format"] = json!("Zip");
            v["intact"] = json!(d.overall == Status::Intact);
            v["repairable"] = json!(d.overall != Status::Intact && d.overall != Status::Unrecoverable);
            Ok(v)
        }
        Ok(f) => Err(Error::Archive(format!("diagnostic {f:?} non géré"))),
        Err(e) => Err(e),
    }
}

/// Extraction sûre : {files, bytes, rejected:[[nom,raison]]}.
fn extract_inner(path: &Path, dest: &Path, l: &Limits, pw: Option<&Secret>) -> Result<Value> {
    let (files, bytes, rejected) = match detect(path)? {
        Format::Zip => {
            let r = zip_engine::extract(path, dest, l, pw)?;
            (r.files, r.bytes, r.rejected)
        }
        Format::SevenZ => {
            let r = sevenz::extract(path, dest, l, pw)?;
            (r.files, r.bytes, r.rejected)
        }
        Format::Tar | Format::Gzip | Format::Xz => {
            let r = tar_engine::extract(path, dest, l)?;
            (r.files, r.bytes, r.rejected)
        }
        _ => return Err(Error::Archive("format non géré pour l'extraction".into())),
    };
    Ok(json!({"files": files, "bytes": bytes, "rejected": rejected}))
}

/// Création : `fmt` ∈ zip | 7z | tar | tar.gz | tar.xz. `out` ne doit pas exister.
/// Mot de passe : AES-256 pour zip et 7z uniquement (refusé pour les formats tar : jamais ignoré en silence).
pub fn create(out: &Path, inputs: &[PathBuf], fmt: &str, pw: Option<&Secret>) -> Result<Value> {
    if non_empty(pw).is_some() && !matches!(fmt, "zip" | "7z") {
        return Err(Error::Archive(format!("le format {fmt} ne gère pas le chiffrement : utilisez zip ou 7z")));
    }
    let n = match fmt {
        "zip" => zip_engine::create(out, inputs, pw)?,
        "7z" => sevenz::create(out, inputs, pw)?,
        "tar" => tar_engine::create(out, inputs, Codec::Plain)?,
        "tar.gz" => tar_engine::create(out, inputs, Codec::Gzip)?,
        "tar.xz" => tar_engine::create(out, inputs, Codec::Xz)?,
        other => return Err(Error::Archive(format!("format de création inconnu : {other}"))),
    };
    Ok(json!({"files": n, "out": out, "encrypted": non_empty(pw).is_some()}))
}

/// Réparation vers un NOUVEAU fichier. 7z : fichiers vérifiés récupérés (re-chiffrés avec le même mot de passe).
/// ZIP chiffré : non pris en charge (refusé explicitement).
fn repair_inner(src: &Path, out: &Path, l: &Limits, pw: Option<&Secret>) -> Result<Value> {
    if matches!(detect(src), Ok(Format::SevenZ)) {
        return Ok(js(&sevenz::repair(src, out, l, pw)?));
    }
    if zip_engine::has_encrypted(src).unwrap_or(false) {
        return Err(Error::Archive("la réparation d'un ZIP chiffré n'est pas prise en charge".into()));
    }
    let r = zip_repair::repair(src, out, l)?;
    Ok(js(&r))
}

/// Si `path` est un volume (`.001`), l'assemble dans un fichier temporaire pour l'opération.
fn resolved<T>(path: &Path, f: impl FnOnce(&Path) -> Result<T>) -> Result<T> {
    if volumes::is_volume(path) {
        let tmp = volumes::join(path)?;
        f(tmp.path())
    } else {
        f(path)
    }
}

pub fn list(path: &Path, pw: Option<&Secret>) -> Result<Value> {
    resolved(path, |p| list_inner(p, pw))
}
pub fn test(path: &Path, l: &Limits, pw: Option<&Secret>) -> Result<Value> {
    resolved(path, |p| test_inner(p, l, pw))
}
pub fn extract(path: &Path, dest: &Path, l: &Limits, pw: Option<&Secret>) -> Result<Value> {
    resolved(path, |p| extract_inner(p, dest, l, pw))
}
/// Diagnostic ; un volume manquant est un résultat (archive corrompue), pas une erreur.
pub fn diagnose(path: &Path, l: &Limits, pw: Option<&Secret>) -> Result<Value> {
    match resolved(path, |p| diagnose_inner(p, l, pw)) {
        Err(Error::Archive(m)) if m.starts_with("volume manquant") || m.starts_with("aucun volume") => Ok(json!({
            "format": "Volumes", "overall": "Corrupted", "intact": false, "repairable": false,
            "issues": [m], "files": []})),
        r => r,
    }
}
pub fn repair(src: &Path, out: &Path, l: &Limits, pw: Option<&Secret>) -> Result<Value> {
    resolved(src, |p| repair_inner(p, out, l, pw))
}

/// Ajoute / supprime des éléments vers une NOUVELLE archive du même format (voir `modify`).
/// Avec mot de passe : lecture avec ce mot de passe ET sortie chiffrée avec lui (zip, 7z).
pub fn modify(src: &Path, out: &Path, add: &[PathBuf], remove: &[String], l: &Limits, pw: Option<&Secret>) -> Result<Value> {
    resolved(src, |p| crate::modify::modify(p, out, add, remove, l, pw))
}

/// Découpe une archive en volumes `.001`, `.002`, … ; renvoie les chemins créés.
pub fn split(src: &Path, size: u64) -> Result<Value> {
    Ok(json!({"volumes": volumes::split(src, size)?}))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    #[test]
    fn every_format_roundtrips_through_ops() {
        let d = tempfile::tempdir().unwrap();
        let s = d.path().join("src");
        fs::create_dir_all(&s).unwrap();
        fs::write(s.join("a.txt"), b"salut").unwrap();
        let l = Limits::default();
        for fmt in ["zip", "7z", "tar", "tar.gz", "tar.xz"] {
            let out = d.path().join(format!("o.{fmt}"));
            create(&out, std::slice::from_ref(&s), fmt, None).unwrap();
            assert_eq!(test(&out, &l, None).unwrap()["ok"], true, "{fmt}");
            assert_eq!(diagnose(&out, &l, None).unwrap()["intact"], true, "{fmt}");
            assert!(!list(&out, None).unwrap().as_array().unwrap().is_empty(), "{fmt}");
            let x = d.path().join(format!("x_{fmt}"));
            let r = extract(&out, &x, &l, None).unwrap();
            assert_eq!(r["files"], 1, "{fmt}");
            assert_eq!(fs::read(x.join("src/a.txt")).unwrap(), b"salut", "{fmt}");
        }
        assert!(create(&d.path().join("z"), &[s], "rar", None).is_err());
    }

    #[test]
    fn corrupt_zip_is_repairable_and_repair_never_touches_source() {
        let d = tempfile::tempdir().unwrap();
        let s = d.path().join("src");
        fs::create_dir_all(&s).unwrap();
        fs::write(s.join("a.txt"), b"alpha ".repeat(300)).unwrap();
        fs::write(s.join("b.txt"), b"beta ".repeat(300)).unwrap();
        let z = d.path().join("o.zip");
        create(&z, &[s], "zip", None).unwrap();
        let mut b = fs::read(&z).unwrap();
        let n = b.len();
        b.truncate(n - 30); // coupe la fin : répertoire central endommagé
        fs::write(&z, &b).unwrap();
        let before = fs::read(&z).unwrap();
        let dg = diagnose(&z, &Limits::default(), None).unwrap();
        assert_eq!(dg["intact"], false);
        assert_eq!(dg["repairable"], true, "{dg}");
        let out = d.path().join("fixed.zip");
        let r = repair(&z, &out, &Limits::default(), None).unwrap();
        assert!(r["written"].as_u64().unwrap() >= 1, "{r}");
        assert_eq!(fs::read(&z).unwrap(), before);
    }

    const PW: &str = "Tr\u{e8}s-S3cret#42";

    #[test]
    fn encrypted_zip_and_7z_roundtrip_wrong_and_missing_password() {
        let l = Limits::default();
        let good = Secret::new(PW);
        let bad = Secret::new("mauvais");
        for fmt in ["zip", "7z"] {
            let d = tempfile::tempdir().unwrap();
            let s = d.path().join("src");
            fs::create_dir_all(&s).unwrap();
            fs::write(s.join("a.txt"), b"contenu confidentiel ".repeat(50)).unwrap();
            let z = d.path().join(format!("o.{fmt}"));
            let r = create(&z, std::slice::from_ref(&s), fmt, Some(&good)).unwrap();
            assert_eq!(r["encrypted"], true);
            // le texte clair ne doit pas se retrouver tel quel dans le fichier
            let raw = fs::read(&z).unwrap();
            assert!(!raw.windows(20).any(|w| w == b"contenu confidentiel"), "{fmt}: clair dans l'archive");
            // bon mot de passe
            assert_eq!(test(&z, &l, Some(&good)).unwrap()["ok"], true, "{fmt}");
            assert_eq!(diagnose(&z, &l, Some(&good)).unwrap()["intact"], true, "{fmt}");
            let x = d.path().join("x");
            extract(&z, &x, &l, Some(&good)).unwrap();
            assert_eq!(fs::read(x.join("src/a.txt")).unwrap(), b"contenu confidentiel ".repeat(50), "{fmt}");
            // sans mot de passe / mauvais : erreur typée, rien d'extrait, diagnostic = résultat
            let x2 = d.path().join("x2");
            assert!(matches!(extract(&z, &x2, &l, None), Err(Error::PasswordRequired)), "{fmt} sans mdp");
            let e = extract(&z, &x2, &l, Some(&bad));
            assert!(matches!(e, Err(Error::WrongPassword)), "{fmt} mauvais mdp : {e:?}");
            let files = |p: &Path| -> usize {
                if !p.exists() { 0 } else { walk(p) }
            };
            assert_eq!(files(&x2), 0, "{fmt}: fichiers écrits malgré un mauvais mot de passe");
            assert!(matches!(test(&z, &l, Some(&bad)), Err(Error::WrongPassword)), "{fmt}");
            let dg = diagnose(&z, &l, Some(&bad)).unwrap();
            assert_eq!(dg["intact"], false, "{fmt}");
            assert_eq!(dg["overall"], "WrongPassword", "{fmt}");
            assert_eq!(diagnose(&z, &l, None).unwrap()["overall"], "PasswordRequired", "{fmt}");
            // le mot de passe n'apparaît dans aucun message
            let msg = format!("{:?} {}", extract(&z, &x2, &l, Some(&bad)), diagnose(&z, &l, Some(&bad)).unwrap());
            assert!(!msg.contains("mauvais") && !msg.contains(PW), "{fmt}: fuite {msg}");
        }
    }

    fn walk(p: &Path) -> usize {
        let mut n = 0;
        if let Ok(rd) = fs::read_dir(p) {
            for e in rd.flatten() {
                let m = e.path();
                n += if m.is_dir() { walk(&m) } else { 1 };
            }
        }
        n
    }

    #[test]
    fn password_with_tar_is_refused_not_ignored() {
        let d = tempfile::tempdir().unwrap();
        let f = d.path().join("a.txt");
        fs::write(&f, b"x").unwrap();
        let e = create(&d.path().join("o.tar"), &[f], "tar", Some(&Secret::new("x")));
        assert!(e.is_err());
        assert!(!d.path().join("o.tar").exists());
    }

    #[test]
    fn modify_encrypted_archive_keeps_it_encrypted() {
        let l = Limits::default();
        let pw = Secret::new(PW);
        for fmt in ["zip", "7z"] {
            let d = tempfile::tempdir().unwrap();
            let f = d.path().join("a.txt");
            fs::write(&f, b"AAA").unwrap();
            let g = d.path().join("b.txt");
            fs::write(&g, b"BBB").unwrap();
            let z = d.path().join(format!("o.{fmt}"));
            create(&z, &[f], fmt, Some(&pw)).unwrap();
            let out = d.path().join(format!("m.{fmt}"));
            assert!(modify(&z, &out, std::slice::from_ref(&g), &[], &l, None).is_err(), "{fmt}: sans mdp");
            modify(&z, &out, &[g], &[], &l, Some(&pw)).unwrap();
            assert!(matches!(extract(&out, &d.path().join("n"), &l, None), Err(Error::PasswordRequired)), "{fmt}");
            let x = d.path().join("x");
            extract(&out, &x, &l, Some(&pw)).unwrap();
            assert_eq!(fs::read(x.join("b.txt")).unwrap(), b"BBB");
        }
    }
}
