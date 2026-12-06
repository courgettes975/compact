//! Archives multivolumes « brutes » (`x.7z.001`, `x.7z.002`, … comme 7-Zip) :
//! assemblage (concaténation dans un fichier temporaire) et découpage.
//! Non géré : ZIP segmenté natif (`.z01`, `.z02`, `.zip`) et RAR multivolume.

use crate::{Error, Result};
use std::fs::{self, File, OpenOptions};
use std::io::{self, Read, Write};
use std::path::{Path, PathBuf};
use tempfile::NamedTempFile;

/// Vrai si le nom finit par `.NNN` (trois chiffres).
pub fn is_volume(path: &Path) -> bool {
    volume_index(path).is_some()
}

fn volume_index(path: &Path) -> Option<u32> {
    let ext = path.extension()?.to_str()?;
    (ext.len() == 3 && ext.bytes().all(|b| b.is_ascii_digit())).then(|| ext.parse().ok()).flatten()
}

fn volume_path(first: &Path, n: u32) -> PathBuf {
    first.with_extension(format!("{n:03}"))
}

/// Liste ordonnée des volumes 001..=max. Erreur si un volume intermédiaire manque ou si 001 manque.
pub fn find_volumes(any: &Path) -> Result<Vec<PathBuf>> {
    if !is_volume(any) {
        return Err(Error::Archive("pas un nom de volume (.001, .002, …)".into()));
    }
    let max = (1..=999u32).rev().find(|&n| volume_path(any, n).is_file()).ok_or_else(|| {
        Error::Archive("aucun volume trouvé".into())
    })?;
    let mut v = Vec::new();
    for n in 1..=max {
        let p = volume_path(any, n);
        if !p.is_file() {
            return Err(Error::Archive(format!("volume manquant : {}", p.display())));
        }
        v.push(p);
    }
    Ok(v)
}

/// Assemble les volumes dans un fichier temporaire (supprimé à la destruction de la valeur).
/// Les volumes d'origine ne sont jamais modifiés. Prévoir autant d'espace disque que l'archive.
pub fn join(any: &Path) -> Result<NamedTempFile> {
    let vols = find_volumes(any)?;
    let mut tmp = NamedTempFile::new()?;
    for v in &vols {
        let mut f = File::open(v)?;
        io::copy(&mut f, &mut tmp)?;
    }
    tmp.flush()?;
    Ok(tmp)
}

/// Découpe `src` en volumes de `size` octets : `src.001`, `src.002`, … (aucun écrasement).
pub fn split(src: &Path, size: u64) -> Result<Vec<PathBuf>> {
    if size == 0 {
        return Err(Error::Archive("taille de volume nulle".into()));
    }
    let len = fs::metadata(src)?.len();
    let count = len.div_ceil(size).max(1);
    if count > 999 {
        return Err(Error::Archive(format!("{count} volumes > 999 : augmentez la taille de volume")));
    }
    let name = |n: u64| {
        let mut s = src.as_os_str().to_owned();
        s.push(format!(".{n:03}"));
        PathBuf::from(s)
    };
    if (1..=count).any(|n| name(n).exists()) {
        return Err(Error::Archive("un volume de destination existe déjà (jamais écrasé)".into()));
    }
    let mut f = File::open(src)?;
    let mut out = Vec::new();
    let mut buf = vec![0u8; 1 << 20];
    for n in 1..=count {
        let p = name(n);
        let mut w = OpenOptions::new().write(true).create_new(true).open(&p)?;
        out.push(p);
        let mut left = size;
        while left > 0 {
            // annulation / erreur d'E/S : on supprime les volumes déjà créés par cet appel
            let step = crate::cancel::check().and_then(|()| {
                let want = left.min(buf.len() as u64) as usize;
                let got = f.read(&mut buf[..want])?;
                if got > 0 {
                    w.write_all(&buf[..got])?;
                }
                Ok(got)
            });
            match step {
                Ok(0) => break,
                Ok(got) => left -= got as u64,
                Err(e) => {
                    drop(w);
                    for q in &out {
                        let _ = fs::remove_file(q);
                    }
                    return Err(e);
                }
            }
        }
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn split_then_join_is_identical_and_gap_is_detected() {
        let d = tempfile::tempdir().unwrap();
        let src = d.path().join("a.7z");
        let data: Vec<u8> = (0..10_000u32).map(|i| (i * 7) as u8).collect();
        fs::write(&src, &data).unwrap();
        let vols = split(&src, 4096).unwrap();
        assert_eq!(vols.len(), 3);
        assert_eq!(fs::metadata(&vols[0]).unwrap().len(), 4096);
        let j = join(&vols[0]).unwrap();
        assert_eq!(fs::read(j.path()).unwrap(), data);
        assert!(split(&src, 4096).is_err(), "pas d'écrasement");
        fs::remove_file(&vols[1]).unwrap();
        let e = join(&vols[0]).unwrap_err().to_string();
        assert!(e.contains("volume manquant") && e.contains("002"), "{e}");
        assert!(!is_volume(Path::new("a.7z")) && is_volume(Path::new("a.7z.001")));
    }
}
