//! Façade unique « une opération = un appel » pour les interfaces (GUI).
//! Choisit le moteur selon le format détecté et renvoie du JSON uniforme.
//! Aucune logique de sécurité ici : elle vit dans les moteurs.

use crate::zip_repair::Status;
use crate::tar_engine::{self, Codec};
use crate::{detect, sevenz, volumes, zip_engine, zip_repair, Error, Format, Limits, Result};
use serde_json::{json, Value};
use std::path::{Path, PathBuf};

fn js<T: serde::Serialize>(v: &T) -> Value {
    serde_json::to_value(v).unwrap_or(Value::Null)
}

/// Liste : [{name,size,is_dir,...}].
fn list_inner(path: &Path) -> Result<Value> {
    Ok(match detect(path)? {
        Format::Zip => js(&zip_engine::list(path)?),
        Format::SevenZ => js(&sevenz::list(path)?),
        Format::Tar | Format::Gzip | Format::Xz => js(&tar_engine::list(path)?),
        _ => return Err(Error::Archive("format non géré pour la liste".into())),
    })
}

/// Test d'intégrité : {ok, entries, failed:[[nom,erreur]]}.
fn test_inner(path: &Path, l: &Limits) -> Result<Value> {
    Ok(match detect(path)? {
        Format::Zip => {
            let t = zip_engine::test(path, l)?;
            json!({"ok": t.failed.is_empty(), "entries": t.entries, "failed": t.failed})
        }
        Format::SevenZ => {
            let t = sevenz::test(path, l)?;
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

/// Diagnostic sans écriture : {format, overall, intact, repairable, issues[], files[]}.
/// `repairable` = vrai seulement si un moteur de réparation existe (ZIP).
fn diagnose_inner(path: &Path, l: &Limits) -> Result<Value> {
    match detect(path) {
        Ok(Format::SevenZ) => {
            let d = sevenz::diagnose(path, l)?;
            let mut v = js(&d);
            v["format"] = json!("SevenZ");
            v["intact"] = json!(d.overall == Status::Intact);
            v["repairable"] = json!(false);
            Ok(v)
        }
        Ok(f @ (Format::Tar | Format::Gzip | Format::Xz)) => {
            let t = tar_engine::test(path, l)?;
            let bad = !t.failed.is_empty();
            let issues: Vec<String> = t.failed.iter().map(|(n, e)| format!("{n} : {e}")).collect();
            Ok(json!({"format": format!("{f:?}"), "overall": if bad {"Corrupted"} else {"Intact"},
                      "intact": !bad, "repairable": false, "issues": issues, "files": []}))
        }
        // ZIP, ou signature de tête absente : le diagnostic ZIP sait reconstruire.
        Ok(Format::Zip) | Err(Error::UnknownFormat) => {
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
fn extract_inner(path: &Path, dest: &Path, l: &Limits) -> Result<Value> {
    let (files, bytes, rejected) = match detect(path)? {
        Format::Zip => {
            let r = zip_engine::extract(path, dest, l)?;
            (r.files, r.bytes, r.rejected)
        }
        Format::SevenZ => {
            let r = sevenz::extract(path, dest, l)?;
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
pub fn create(out: &Path, inputs: &[PathBuf], fmt: &str) -> Result<Value> {
    let n = match fmt {
        "zip" => zip_engine::create(out, inputs)?,
        "7z" => sevenz::create(out, inputs)?,
        "tar" => tar_engine::create(out, inputs, Codec::Plain)?,
        "tar.gz" => tar_engine::create(out, inputs, Codec::Gzip)?,
        "tar.xz" => tar_engine::create(out, inputs, Codec::Xz)?,
        other => return Err(Error::Archive(format!("format de création inconnu : {other}"))),
    };
    Ok(json!({"files": n, "out": out}))
}

/// Réparation ZIP vers un NOUVEL fichier (l'original n'est jamais touché).
fn repair_inner(src: &Path, out: &Path, l: &Limits) -> Result<Value> {
    if matches!(detect(src), Ok(Format::SevenZ)) {
        return Ok(js(&sevenz::repair(src, out, l)?));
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

pub fn list(path: &Path) -> Result<Value> {
    resolved(path, list_inner)
}
pub fn test(path: &Path, l: &Limits) -> Result<Value> {
    resolved(path, |p| test_inner(p, l))
}
pub fn extract(path: &Path, dest: &Path, l: &Limits) -> Result<Value> {
    resolved(path, |p| extract_inner(p, dest, l))
}
/// Diagnostic ; un volume manquant est un résultat (archive corrompue), pas une erreur.
pub fn diagnose(path: &Path, l: &Limits) -> Result<Value> {
    match resolved(path, |p| diagnose_inner(p, l)) {
        Err(Error::Archive(m)) if m.starts_with("volume manquant") || m.starts_with("aucun volume") => Ok(json!({
            "format": "Volumes", "overall": "Corrupted", "intact": false, "repairable": false,
            "issues": [m], "files": []})),
        r => r,
    }
}
/// Réparation vers un NOUVEAU fichier : 7z → récupération des fichiers vérifiés ; sinon ZIP.
pub fn repair(src: &Path, out: &Path, l: &Limits) -> Result<Value> {
    resolved(src, |p| repair_inner(p, out, l))
}

/// Ajoute / supprime des éléments vers une NOUVELLE archive du même format (voir `modify`).
pub fn modify(src: &Path, out: &Path, add: &[PathBuf], remove: &[String], l: &Limits) -> Result<Value> {
    resolved(src, |p| crate::modify::modify(p, out, add, remove, l))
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
            create(&out, std::slice::from_ref(&s), fmt).unwrap();
            assert_eq!(test(&out, &l).unwrap()["ok"], true, "{fmt}");
            assert_eq!(diagnose(&out, &l).unwrap()["intact"], true, "{fmt}");
            assert!(!list(&out).unwrap().as_array().unwrap().is_empty(), "{fmt}");
            let x = d.path().join(format!("x_{fmt}"));
            let r = extract(&out, &x, &l).unwrap();
            assert_eq!(r["files"], 1, "{fmt}");
            assert_eq!(fs::read(x.join("src/a.txt")).unwrap(), b"salut", "{fmt}");
        }
        assert!(create(&d.path().join("z"), &[s], "rar").is_err());
    }

    #[test]
    fn corrupt_zip_is_repairable_and_repair_never_touches_source() {
        let d = tempfile::tempdir().unwrap();
        let s = d.path().join("src");
        fs::create_dir_all(&s).unwrap();
        fs::write(s.join("a.txt"), b"alpha ".repeat(300)).unwrap();
        fs::write(s.join("b.txt"), b"beta ".repeat(300)).unwrap();
        let z = d.path().join("o.zip");
        create(&z, &[s], "zip").unwrap();
        let mut b = fs::read(&z).unwrap();
        let n = b.len();
        b.truncate(n - 30); // coupe la fin : répertoire central endommagé
        fs::write(&z, &b).unwrap();
        let before = fs::read(&z).unwrap();
        let dg = diagnose(&z, &Limits::default()).unwrap();
        assert_eq!(dg["intact"], false);
        assert_eq!(dg["repairable"], true, "{dg}");
        let out = d.path().join("fixed.zip");
        let r = repair(&z, &out, &Limits::default()).unwrap();
        assert!(r["written"].as_u64().unwrap() >= 1, "{r}");
        assert_eq!(fs::read(&z).unwrap(), before);
    }
}

