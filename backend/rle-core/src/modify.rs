//! Ajout / suppression d'éléments dans une archive existante, par RECONSTRUCTION :
//! extraction sûre vers un dossier temporaire, modification, création d'une NOUVELLE
//! archive du même format, puis test. L'original n'est jamais touché ; `out` ne doit pas exister.
//! Les paramètres de compression et les métadonnées fines (dates, droits) ne sont pas conservés.

use crate::{ops, sanitize_entry_path, tar_engine, Error, Format, Limits, Result, Secret};
use serde_json::{json, Value};
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

fn copy_tree(from: &Path, to: &Path) -> Result<u64> {
    let meta = fs::symlink_metadata(from)?;
    if meta.file_type().is_symlink() {
        return Ok(0); // jamais suivi
    }
    if meta.is_dir() {
        fs::create_dir_all(to)?;
        let mut n = 0;
        for e in fs::read_dir(from)? {
            let e = e?;
            n += copy_tree(&e.path(), &to.join(e.file_name()))?;
        }
        Ok(n)
    } else {
        fs::copy(from, to)?;
        Ok(1)
    }
}

/// Format de sortie = format de l'archive source.
fn out_format(src: &Path) -> Result<&'static str> {
    Ok(match crate::detect(src)? {
        Format::Zip => "zip",
        Format::SevenZ => "7z",
        Format::Tar => "tar",
        Format::Gzip | Format::Xz if tar_engine::is_tar(src)? => {
            if crate::detect(src)? == Format::Gzip { "tar.gz" } else { "tar.xz" }
        }
        _ => return Err(Error::Archive("format non modifiable (flux simple ou non géré)".into())),
    })
}

pub fn modify(src: &Path, out: &Path, add: &[PathBuf], remove: &[String], limits: &Limits, pw: Option<&Secret>) -> Result<Value> {
    if out.exists() {
        return Err(Error::Archive("la destination existe déjà (jamais écrasée)".into()));
    }
    if add.is_empty() && remove.is_empty() {
        return Err(Error::Archive("rien à modifier".into()));
    }
    let fmt = out_format(src)?;
    let stage = tempfile::tempdir()?;
    let root = stage.path().join("content");
    let ex = ops::extract(src, &root, limits, pw)?;
    if ex["rejected"].as_array().is_some_and(|a| !a.is_empty()) {
        return Err(Error::Archive(format!(
            "modification annulée : des entrées ont été refusées à l'extraction ({})", ex["rejected"]
        )));
    }
    fs::create_dir_all(&root)?;

    let mut removed = 0u64;
    for name in remove {
        let rel = sanitize_entry_path(name.trim_end_matches('/'), limits)?;
        let target = root.join(rel);
        match fs::symlink_metadata(&target) {
            Ok(m) if m.is_dir() => fs::remove_dir_all(&target)?,
            Ok(_) => fs::remove_file(&target)?,
            Err(e) if e.kind() == io::ErrorKind::NotFound => {
                return Err(Error::Archive(format!("élément à supprimer introuvable : {name}")))
            }
            Err(e) => return Err(e.into()),
        }
        removed += 1;
    }
    let mut added = 0u64;
    for p in add {
        let name = p.file_name().ok_or_else(|| Error::Archive("entrée sans nom".into()))?;
        let target = root.join(name);
        if target.exists() {
            return Err(Error::Archive(format!(
                "{} existe déjà dans l'archive (pas d'écrasement : supprimez-le d'abord)", name.to_string_lossy()
            )));
        }
        added += copy_tree(p, &target)?;
    }

    let mut kids: Vec<PathBuf> = fs::read_dir(&root)?.map(|e| e.map(|e| e.path())).collect::<io::Result<_>>()?;
    kids.sort();
    if kids.is_empty() {
        return Err(Error::Archive("l'archive résultante serait vide".into()));
    }
    ops::create(out, &kids, fmt, pw)?;
    let t = ops::test(out, limits, pw);
    let ok = t.as_ref().is_ok_and(|v| v["ok"] == true);
    if !ok {
        let _ = fs::remove_file(out);
        return Err(Error::Archive("l'archive reconstruite n'a pas passé le test : supprimée".into()));
    }
    Ok(json!({"format": fmt, "added": added, "removed": removed, "verified": true, "out": out}))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn add_and_remove_in_every_format_keeps_original() {
        let l = Limits::default();
        for fmt in ["zip", "7z", "tar", "tar.gz", "tar.xz"] {
            let d = tempfile::tempdir().unwrap();
            let s = d.path().join("box");
            fs::create_dir_all(s.join("sub")).unwrap();
            fs::write(s.join("a.txt"), b"AAA").unwrap();
            fs::write(s.join("sub/b.txt"), b"BBB").unwrap();
            let z = d.path().join(format!("o.{fmt}"));
            ops::create(&z, std::slice::from_ref(&s), fmt, None).unwrap();
            let before = fs::read(&z).unwrap();
            let newf = d.path().join("c.txt");
            fs::write(&newf, b"CCC").unwrap();
            let out = d.path().join(format!("m.{fmt}"));
            let r = modify(&z, &out, std::slice::from_ref(&newf), &["box/a.txt".into()], &l, None).unwrap();
            assert_eq!(r["verified"], true, "{fmt}");
            assert_eq!(fs::read(&z).unwrap(), before, "{fmt}: original modifié");
            let x = d.path().join("x");
            ops::extract(&out, &x, &l, None).unwrap();
            assert!(!x.join("box/a.txt").exists(), "{fmt}");
            assert_eq!(fs::read(x.join("box/sub/b.txt")).unwrap(), b"BBB", "{fmt}");
            assert_eq!(fs::read(x.join("c.txt")).unwrap(), b"CCC", "{fmt}");
            // refus : destination existante, doublon, suppression d'un absent
            assert!(modify(&z, &out, std::slice::from_ref(&newf), &[], &l, None).is_err());
            let out2 = d.path().join(format!("m2.{fmt}"));
            assert!(modify(&out, &out2, &[newf], &[], &l, None).is_err(), "{fmt}: doublon accepté");
            assert!(modify(&z, &out2, &[], &["nope.txt".into()], &l, None).is_err());
            assert!(!out2.exists());
        }
    }

    #[test]
    fn traversal_name_in_remove_is_refused() {
        let d = tempfile::tempdir().unwrap();
        let f = d.path().join("a.txt");
        fs::write(&f, b"x").unwrap();
        let z = d.path().join("o.zip");
        ops::create(&z, &[f], "zip", None).unwrap();
        let r = modify(&z, &d.path().join("m.zip"), &[], &["../evil".into()], &Limits::default(), None);
        assert!(r.is_err());
    }
}

