//! Façade unique « une opération = un appel » pour les interfaces (CLI, GUI).
//! Choisit le moteur selon le format détecté et renvoie du JSON uniforme.
//! Aucune logique de sécurité ici : elle vit dans les moteurs.
//! Mots de passe : `Option<&Secret>` ; jamais copiés dans le JSON ni dans les messages.

use crate::secret::non_empty;
use crate::tar_engine::{self, Codec};
use crate::zip_repair::Status;
use crate::profile::Profile;
use crate::{detect, iso_engine, sevenz, volumes, zip_engine, zip_repair, Error, Format, Limits, Result, Secret};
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
            let mut v = json!({"ok": t.failed.is_empty(), "entries": t.entries, "failed": t.failed});
            if !tar_engine::has_data_checksum(path)? {
                v["warning"] = json!("TAR brut : le format n'a aucune somme de contrôle des données ; seule la structure (en-têtes) est vérifiée");
            }
            v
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
            let warn: Vec<&str> = if !bad && !tar_engine::has_data_checksum(path)? {
                vec!["TAR brut : aucune somme de contrôle des données ; seule la structure est vérifiée"]
            } else {
                vec![]
            };
            Ok(json!({"format": format!("{f:?}"), "overall": if bad {"Corrupted"} else {"Intact"},
                      "intact": !bad, "repairable": false, "issues": issues, "warnings": warn, "files": []}))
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
    create_with(out, inputs, fmt, &CreateOpts::default(), pw)
}

/// Options de création : niveau (0-9) et compression intelligente (ZIP).
#[derive(Debug, Clone, Copy, Default)]
pub struct CreateOpts {
    pub level: Option<u8>,
    pub smart: bool,
}

pub fn create_with(out: &Path, inputs: &[PathBuf], fmt: &str, o: &CreateOpts, pw: Option<&Secret>) -> Result<Value> {
    if non_empty(pw).is_some() && !matches!(fmt, "zip" | "7z") {
        return Err(Error::Archive(format!("le format {fmt} ne gère pas le chiffrement : utilisez zip ou 7z")));
    }
    if o.level.is_some_and(|l| l > 9) {
        return Err(Error::Archive("niveau hors 0-9".into()));
    }
    let n = match fmt {
        "zip" => zip_engine::create_opts(out, inputs, pw, o.level, o.smart)?,
        "7z" => sevenz::create_opts(out, inputs, pw, o.level)?,
        "tar" => tar_engine::create(out, inputs, Codec::Plain)?,
        "tar.gz" => tar_engine::create_opts(out, inputs, Codec::Gzip, o.level)?,
        "tar.xz" => tar_engine::create_opts(out, inputs, Codec::Xz, o.level)?,
        "iso" => iso_engine::create(out, inputs)?,
        other => return Err(Error::Archive(format!("format de création inconnu : {other}"))),
    };
    Ok(json!({"files": n, "out": out, "encrypted": non_empty(pw).is_some(), "format": fmt, "level": o.level}))
}

/// Création selon un profil. Un profil « chiffré » exige un mot de passe (jamais lu du profil).
pub fn create_profile(out: &Path, inputs: &[PathBuf], p: &Profile, pw: Option<&Secret>) -> Result<Value> {
    p.validate()?;
    if p.encrypt && non_empty(pw).is_none() {
        return Err(Error::PasswordRequired);
    }
    let mut r = create_with(out, inputs, &p.format, &CreateOpts { level: p.level, smart: p.smart }, if p.encrypt { pw } else { None })?;
    r["profile"] = json!(p.name);
    Ok(r)
}

fn dir_bytes(p: &Path) -> u64 {
    let Ok(m) = std::fs::symlink_metadata(p) else { return 0 };
    if m.file_type().is_symlink() {
        0
    } else if m.is_dir() {
        std::fs::read_dir(p).map(|d| d.flatten().map(|e| dir_bytes(&e.path())).sum()).unwrap_or(0)
    } else {
        m.len()
    }
}

/// Compare les algorithmes sur les entrées données. Écrit seulement dans un dossier temporaire
/// (supprimé ensuite). Chaque candidat : `runs` créations chronométrées, médiane/min/max, taille,
/// puis relecture complète de la dernière archive (`test`). Les durées dépendent de la machine.
pub fn bench(inputs: &[PathBuf], runs: u32) -> Result<Value> {
    use std::time::Instant;
    let runs = runs.clamp(1, 20);
    let tmp = tempfile::tempdir()?;
    let total: u64 = inputs.iter().map(|p| dir_bytes(p)).sum();
    let cands: [(&str, u8); 7] =
        [("zip", 1), ("zip", 6), ("zip", 9), ("7z", 1), ("7z", 6), ("tar.gz", 6), ("tar.xz", 6)];
    let mut rows = Vec::new();
    for (fmt, lvl) in cands {
        let mut times = Vec::new();
        let mut size = 0u64;
        let mut verified = false;
        let mut err: Option<String> = None;
        for i in 0..runs {
            let out = tmp.path().join(format!("b-{fmt}-{lvl}-{i}"));
            let t = Instant::now();
            match create_with(&out, inputs, fmt, &CreateOpts { level: Some(lvl), smart: false }, None) {
                Ok(_) => times.push(t.elapsed().as_secs_f64() * 1000.0),
                Err(Error::Cancelled) => return Err(Error::Cancelled),
                Err(e) => {
                    err = Some(e.to_string());
                    break;
                }
            }
            size = std::fs::metadata(&out).map(|m| m.len()).unwrap_or(0);
            if i + 1 == runs {
                verified = test(&out, &Limits::default(), None).map(|v| v["ok"] == true).unwrap_or(false);
            }
            let _ = std::fs::remove_file(&out);
        }
        times.sort_by(|a, b| a.total_cmp(b));
        let med = times.get(times.len() / 2).copied();
        rows.push(json!({
            "format": fmt, "level": lvl, "runs": times.len(), "error": err, "verified": verified,
            "bytes": size, "ratio": if total > 0 { size as f64 / total as f64 } else { 0.0 },
            "median_ms": med, "min_ms": times.first(), "max_ms": times.last(),
        }));
    }
    Ok(json!({
        "input_bytes": total, "runs": runs, "os": std::env::consts::OS,
        "cpus": std::thread::available_parallelism().map(|n| n.get()).unwrap_or(1),
        "note": "durées propres à cette machine ; relancer pour mesurer la variance (min/max)",
        "results": rows,
    }))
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

/// Aperçu d'une entrée : au plus 64 Kio lus, rien d'écrit. Texte UTF-8 si possible, sinon hexdump.
pub fn preview(path: &Path, entry: &str, max_bytes: usize, pw: Option<&Secret>) -> Result<Value> {
    let max = max_bytes.clamp(1, 64 * 1024);
    let (bytes, size) = resolved(path, |p| match detect(p)? {
        Format::Zip => zip_engine::preview(p, entry, max, pw),
        Format::SevenZ => sevenz::preview(p, entry, max, pw),
        Format::Tar | Format::Gzip | Format::Xz => tar_engine::preview(p, entry, max),
        _ => Err(Error::UnknownFormat),
    })?;
    let truncated = size == 0 && bytes.len() == max || size > bytes.len() as u64;
    // texte : UTF-8 valide (une coupure au milieu d'un caractère final est tolérée), sans NUL
    let valid = match std::str::from_utf8(&bytes) {
        Ok(_) => bytes.len(),
        Err(e) if e.error_len().is_none() => e.valid_up_to(),
        Err(_) => 0,
    };
    if valid > 0 && valid + 3 >= bytes.len() && !bytes.contains(&0) {
        let text = String::from_utf8_lossy(&bytes[..valid]).into_owned();
        return Ok(json!({"kind": "text", "text": text, "size": size, "shown": valid, "truncated": truncated}));
    }
    if bytes.is_empty() {
        return Ok(json!({"kind": "text", "text": "", "size": size, "shown": 0, "truncated": false}));
    }
    let hex: Vec<String> = bytes
        .chunks(16)
        .take(32)
        .enumerate()
        .map(|(i, c)| {
            let h: Vec<String> = c.iter().map(|b| format!("{b:02x}")).collect();
            let a: String = c.iter().map(|&b| if (0x20..0x7f).contains(&b) { b as char } else { '.' }).collect();
            format!("{:08x}  {:<47}  {a}", i * 16, h.join(" "))
        })
        .collect();
    Ok(json!({"kind": "binary", "hex": hex, "size": size, "shown": hex.len() * 16, "truncated": true}))
}

fn copy_tree(src: &Path, dst: &Path, copied: &mut u64, skipped: &mut Vec<(String, String)>) -> Result<()> {
    let m = std::fs::symlink_metadata(src)?;
    if m.file_type().is_symlink() {
        skipped.push((dst.display().to_string(), "lien symbolique ignoré".into()));
    } else if m.is_dir() {
        std::fs::create_dir_all(dst)?;
        for e in std::fs::read_dir(src)? {
            let e = e?;
            copy_tree(&e.path(), &dst.join(e.file_name()), copied, skipped)?;
        }
    } else {
        match std::fs::OpenOptions::new().write(true).create_new(true).open(dst) {
            Ok(mut o) => {
                std::io::copy(&mut std::fs::File::open(src)?, &mut o)?;
                *copied += 1;
            }
            Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => {
                skipped.push((dst.display().to_string(), "existe déjà (non écrasé)".into()));
            }
            Err(e) => return Err(e.into()),
        }
    }
    Ok(())
}

/// Extrait SEULEMENT les entrées choisies vers `dest` (double panneau). L'archive est d'abord
/// extraite en sécurité (mêmes limites/refus) dans un dossier temporaire supprimé ensuite, puis la
/// sélection est copiée sans écraser. Coût : espace temporaire ≈ contenu décompressé.
pub fn extract_selected(path: &Path, names: &[String], dest: &Path, l: &Limits, pw: Option<&Secret>) -> Result<Value> {
    if names.is_empty() {
        return Err(Error::Archive("aucune entrée sélectionnée".into()));
    }
    let tmp = tempfile::tempdir()?;
    let r = extract(path, tmp.path(), l, pw)?;
    std::fs::create_dir_all(dest)?;
    let (mut copied, mut skipped) = (0u64, Vec::new());
    for n in names {
        let rel = crate::sanitize_entry_path(n.trim_end_matches('/'), l)?;
        let src = tmp.path().join(&rel);
        if std::fs::symlink_metadata(&src).is_err() {
            skipped.push((n.clone(), "absente après extraction sûre (refusée ?)".into()));
            continue;
        }
        let leaf = rel.file_name().ok_or_else(|| Error::Archive("nom invalide".into()))?;
        copy_tree(&src, &dest.join(leaf), &mut copied, &mut skipped)?;
    }
    Ok(json!({"copied": copied, "skipped": skipped, "rejected": r["rejected"]}))
}

/// Liste un dossier du disque (panneau de droite). Lecture seule, liens non suivis, 5000 entrées max.
pub fn list_dir(path: &Path) -> Result<Value> {
    let mut v: Vec<(bool, String, u64)> = Vec::new();
    for e in std::fs::read_dir(path)?.flatten().take(5000) {
        let Ok(m) = std::fs::symlink_metadata(e.path()) else { continue };
        if m.file_type().is_symlink() {
            continue;
        }
        v.push((m.is_dir(), e.file_name().to_string_lossy().into_owned(), if m.is_dir() { 0 } else { m.len() }));
    }
    v.sort_by(|a, b| b.0.cmp(&a.0).then(a.1.to_lowercase().cmp(&b.1.to_lowercase())));
    let entries: Vec<Value> = v.into_iter().map(|(d, n, s)| json!({"name": n, "is_dir": d, "size": s})).collect();
    Ok(json!({"path": path, "parent": path.parent(), "entries": entries}))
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

    fn sample(d: &Path) -> PathBuf {
        let s = d.join("src");
        fs::create_dir_all(&s).unwrap();
        // texte très compressible + faux « jpg » incompressible-ish
        fs::write(s.join("t.txt"), "bonjour le monde ".repeat(20000)).unwrap();
        let noise: Vec<u8> = (0..60000u32).map(|i| (i.wrapping_mul(2654435761) >> 13) as u8).collect();
        fs::write(s.join("photo.jpg"), noise).unwrap();
        s
    }

    #[test]
    fn higher_level_is_not_bigger_and_roundtrips() {
        let d = tempfile::tempdir().unwrap();
        let s = sample(d.path());
        for fmt in ["zip", "7z", "tar.gz", "tar.xz"] {
            let lo = d.path().join(format!("lo.{fmt}"));
            let hi = d.path().join(format!("hi.{fmt}"));
            create_with(&lo, std::slice::from_ref(&s), fmt, &CreateOpts { level: Some(1), smart: false }, None).unwrap();
            create_with(&hi, std::slice::from_ref(&s), fmt, &CreateOpts { level: Some(9), smart: false }, None).unwrap();
            assert!(fs::metadata(&hi).unwrap().len() <= fs::metadata(&lo).unwrap().len(), "{fmt}");
            assert_eq!(test(&hi, &Limits::default(), None).unwrap()["ok"], true, "{fmt}");
        }
        assert!(create_with(&d.path().join("bad.zip"), &[s], "zip", &CreateOpts { level: Some(10), smart: false }, None).is_err());
    }

    #[test]
    fn smart_mode_stores_already_compressed_files() {
        let d = tempfile::tempdir().unwrap();
        let s = sample(d.path());
        let out = d.path().join("smart.zip");
        create_with(&out, &[s], "zip", &CreateOpts { level: Some(6), smart: true }, None).unwrap();
        let mut ar = zip::ZipArchive::new(fs::File::open(&out).unwrap()).unwrap();
        let jpg = ar.by_name("src/photo.jpg").unwrap();
        assert_eq!(jpg.compression(), zip::CompressionMethod::Stored);
        drop(jpg);
        assert_eq!(ar.by_name("src/t.txt").unwrap().compression(), zip::CompressionMethod::Deflated);
        assert_eq!(test(&out, &Limits::default(), None).unwrap()["ok"], true);
    }

    #[test]
    fn every_builtin_profile_works_and_secure_needs_password() {
        let d = tempfile::tempdir().unwrap();
        let s = sample(d.path());
        let pw = Secret::new("Prof#1".to_string());
        for p in crate::profile::builtin() {
            let out = d.path().join(format!("p-{}.{}", p.name, p.format));
            let r = create_profile(&out, std::slice::from_ref(&s), &p, Some(&pw)).unwrap();
            assert_eq!(r["profile"], p.name.as_str());
            let key = if p.encrypt { Some(&pw) } else { None };
            assert_eq!(test(&out, &Limits::default(), key).unwrap()["ok"], true, "{}", p.name);
        }
        let secure = crate::profile::by_name("secure").unwrap();
        let e = create_profile(&d.path().join("nopw.7z"), &[s], &secure, None).unwrap_err();
        assert!(matches!(e, Error::PasswordRequired));
        assert!(!d.path().join("nopw.7z").exists());
    }

    #[test]
    fn bench_reports_verified_rows_and_leaves_no_files() {
        let d = tempfile::tempdir().unwrap();
        let s = sample(d.path());
        let before: Vec<_> = fs::read_dir(d.path()).unwrap().flatten().map(|e| e.file_name()).collect();
        let r = bench(&[s], 2).unwrap();
        let rows = r["results"].as_array().unwrap();
        assert_eq!(rows.len(), 7);
        for row in rows {
            assert_eq!(row["verified"], true, "{row}");
            assert_eq!(row["runs"], 2);
            assert!(row["min_ms"].as_f64().unwrap() <= row["max_ms"].as_f64().unwrap());
        }
        let after: Vec<_> = fs::read_dir(d.path()).unwrap().flatten().map(|e| e.file_name()).collect();
        assert_eq!(before, after);
    }

    #[test]
    fn preview_all_formats_text_binary_truncation_and_errors() {
        let d = tempfile::tempdir().unwrap();
        let s = d.path().join("src");
        fs::create_dir_all(&s).unwrap();
        fs::write(s.join("note.txt"), "héllo aperçu").unwrap();
        fs::write(s.join("big.txt"), "x".repeat(200_000)).unwrap();
        fs::write(s.join("bin.dat"), [0u8, 1, 2, 255, 254, 0, 7]).unwrap();
        let pw = Secret::new("Pv#1".to_string());
        for fmt in ["zip", "7z", "tar", "tar.gz", "tar.xz"] {
            let out = d.path().join(format!("p.{fmt}"));
            create(&out, std::slice::from_ref(&s), fmt, None).unwrap();
            let r = preview(&out, "src/note.txt", 4096, None).unwrap();
            assert_eq!((r["kind"].as_str(), r["text"].as_str()), (Some("text"), Some("héllo aperçu")), "{fmt}");
            assert_eq!(r["truncated"], false, "{fmt}");
            let big = preview(&out, "src/big.txt", 1000, None).unwrap();
            assert_eq!(big["shown"], 1000, "{fmt}");
            assert_eq!(big["truncated"], true, "{fmt}");
            let b = preview(&out, "src/bin.dat", 4096, None).unwrap();
            assert_eq!(b["kind"], "binary", "{fmt}");
            assert!(b["hex"][0].as_str().unwrap().contains("00 01 02 ff fe"), "{fmt}");
            assert!(preview(&out, "src/absent.txt", 10, None).is_err(), "{fmt}");
        }
        for fmt in ["zip", "7z"] {
            let out = d.path().join(format!("e.{fmt}"));
            create(&out, std::slice::from_ref(&s), fmt, Some(&pw)).unwrap();
            assert_eq!(preview(&out, "src/note.txt", 4096, Some(&pw)).unwrap()["text"], "héllo aperçu", "{fmt}");
            let bad = Secret::new("faux".to_string());
            assert!(matches!(preview(&out, "src/note.txt", 4096, Some(&bad)), Err(Error::WrongPassword | Error::PasswordRequired)), "{fmt}");
        }
        // aperçu = lecture seule : rien n'est écrit à côté
        assert!(!d.path().join("src/src").exists());
    }

    #[test]
    fn extract_selected_copies_only_chosen_without_overwrite() {
        let d = tempfile::tempdir().unwrap();
        let s = d.path().join("src");
        fs::create_dir_all(s.join("sub")).unwrap();
        fs::write(s.join("a.txt"), "A").unwrap();
        fs::write(s.join("b.txt"), "B").unwrap();
        fs::write(s.join("sub/c.txt"), "C").unwrap();
        let z = d.path().join("s.zip");
        create(&z, std::slice::from_ref(&s), "zip", None).unwrap();
        let dest = d.path().join("dest");
        let names = vec!["src/a.txt".to_string(), "src/sub/".to_string()];
        let r = extract_selected(&z, &names, &dest, &Limits::default(), None).unwrap();
        assert_eq!(r["copied"], 2);
        assert_eq!(fs::read(dest.join("a.txt")).unwrap(), b"A");
        assert_eq!(fs::read(dest.join("sub/c.txt")).unwrap(), b"C");
        assert!(!dest.join("b.txt").exists());
        // 2e passage : rien d'écrasé
        fs::write(dest.join("a.txt"), "LOCAL").unwrap();
        let r2 = extract_selected(&z, &names[..1], &dest, &Limits::default(), None).unwrap();
        assert_eq!(r2["copied"], 0);
        assert_eq!(fs::read(dest.join("a.txt")).unwrap(), b"LOCAL");
        assert!(extract_selected(&z, &["../evil".to_string()], &dest, &Limits::default(), None).is_err());
        assert!(extract_selected(&z, &[], &dest, &Limits::default(), None).is_err());
    }

    #[test]
    fn list_dir_sorts_dirs_first_and_skips_nothing_else() {
        let d = tempfile::tempdir().unwrap();
        fs::create_dir(d.path().join("Zdir")).unwrap();
        fs::write(d.path().join("a.txt"), "12345").unwrap();
        let r = list_dir(d.path()).unwrap();
        let e = r["entries"].as_array().unwrap();
        assert_eq!(e[0]["name"], "Zdir");
        assert_eq!(e[1]["size"], 5);
        assert!(list_dir(&d.path().join("absent")).is_err());
    }
}
