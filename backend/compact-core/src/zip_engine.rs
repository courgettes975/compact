//! Moteur ZIP : création, liste, extraction sûre, test d'intégrité.
//! Toute archive est hostile : chemins validés, limites appliquées, liens refusés,
//! aucun fichier existant écrasé.

use crate::secret::non_empty;
use crate::{sanitize_entry_path, Error, Limits, Result, Secret};
use serde::Serialize;
use std::fs::{self, File, OpenOptions};
use std::io::{self, Read, Write};
use std::path::{Path, PathBuf};
use zip::read::ZipReadOptions;
use zip::write::{FileOptions, SimpleFileOptions};
use zip::{AesMode, CompressionMethod, ZipArchive, ZipWriter};

fn zerr(e: zip::result::ZipError) -> Error {
    use zip::result::ZipError as Z;
    match e {
        Z::InvalidPassword => Error::WrongPassword,
        Z::UnsupportedArchive(m) if m == Z::PASSWORD_REQUIRED => Error::PasswordRequired,
        other => Error::Archive(other.to_string()),
    }
}

#[derive(Debug, Clone, Serialize)]
pub struct EntryInfo {
    pub name: String,
    pub size: u64,
    pub compressed: u64,
    pub is_dir: bool,
}

#[derive(Debug, Default, Serialize)]
pub struct ExtractReport {
    pub files: u64,
    pub bytes: u64,
    /// Entrées refusées : (nom, raison). Jamais ignorées silencieusement.
    pub rejected: Vec<(String, String)>,
}

/// Vrai si au moins une entrée est chiffrée.
pub fn has_encrypted(path: &Path) -> Result<bool> {
    let mut ar = ZipArchive::new(File::open(path)?).map_err(zerr)?;
    for i in 0..ar.len() {
        if ar.by_index_raw(i).map_err(zerr)?.encrypted() {
            return Ok(true);
        }
    }
    Ok(false)
}

/// Some(_) si l'erreur est liée au mot de passe (absent ou incorrect).
fn zerr_kind(e: &zip::result::ZipError) -> Option<()> {
    use zip::result::ZipError as Z;
    match e {
        Z::InvalidPassword => Some(()),
        Z::UnsupportedArchive(m) if *m == Z::PASSWORD_REQUIRED => Some(()),
        _ => None,
    }
}

pub fn list(path: &Path) -> Result<Vec<EntryInfo>> {
    let mut ar = ZipArchive::new(File::open(path)?).map_err(zerr)?;
    let mut out = Vec::with_capacity(ar.len());
    for i in 0..ar.len() {
        let f = ar.by_index_raw(i).map_err(zerr)?;
        out.push(EntryInfo {
            name: f.name().map_err(zerr)?.into_owned(),
            size: f.size(),
            compressed: f.compressed_size(),
            is_dir: f.is_dir(),
        });
    }
    Ok(out)
}

/// Extensions déjà compressées : les recompresser fait perdre du temps pour ~0 gain.
pub fn is_already_compressed(name: &str) -> bool {
    const EXT: &[&str] = &[
        "zip", "7z", "gz", "xz", "bz2", "zst", "rar", "jpg", "jpeg", "png", "gif", "webp", "heic", "mp3", "aac",
        "ogg", "flac", "mp4", "mkv", "avi", "mov", "webm", "pdf", "docx", "xlsx", "pptx", "jar", "apk",
    ];
    name.rsplit_once('.').is_some_and(|(_, e)| EXT.contains(&e.to_ascii_lowercase().as_str()))
}

fn add_path<W: Write + io::Seek>(
    zw: &mut ZipWriter<W>,
    full: &Path,
    name: &str,
    opts: FileOptions<'_, '_, ()>,
    smart: bool,
    count: &mut u64,
) -> Result<()> {
    let meta = fs::symlink_metadata(full)?;
    if meta.file_type().is_symlink() {
        return Ok(()); // les liens ne sont jamais suivis ni archivés
    }
    if meta.is_dir() {
        zw.add_directory(format!("{name}/"), opts).map_err(zerr)?;
        let mut kids: Vec<_> = fs::read_dir(full)?.collect::<io::Result<_>>()?;
        kids.sort_by_key(|e| e.file_name());
        for k in kids {
            let child = format!("{name}/{}", k.file_name().to_string_lossy());
            add_path(zw, &k.path(), &child, opts, smart, count)?;
        }
    } else {
        // compression « intelligente » : fichier déjà compressé → stocké tel quel
        let o = if smart && is_already_compressed(name) { opts.compression_method(CompressionMethod::Stored).compression_level(None) } else { opts };
        zw.start_file(name, o).map_err(zerr)?;
        io::copy(&mut File::open(full)?, zw)?;
        *count += 1;
    }
    Ok(())
}

/// Crée un ZIP (Deflate). `out` ne doit pas exister. Renvoie le nombre de fichiers.
pub fn create(out: &Path, inputs: &[PathBuf], pw: Option<&Secret>) -> Result<u64> {
    create_opts(out, inputs, pw, None, false)
}

/// Comme `create`, avec niveau Deflate (0-9) et compression intelligente optionnels.
pub fn create_opts(out: &Path, inputs: &[PathBuf], pw: Option<&Secret>, level: Option<u8>, smart: bool) -> Result<u64> {
    let f = OpenOptions::new().write(true).create_new(true).open(out)?;
    // Archive partielle (erreur, disque plein, annulation) : on la supprime, on l'a créée nous-mêmes.
    let r = create_inner(f, inputs, pw, level, smart);
    if r.is_err() {
        let _ = fs::remove_file(out);
    }
    r.map_err(crate::cancel::map_io)
}

fn create_inner(f: File, inputs: &[PathBuf], pw: Option<&Secret>, level: Option<u8>, smart: bool) -> Result<u64> {
    let mut zw = ZipWriter::new(crate::cancel::CancelWriter(f));
    // Niveau 0 = stockage (pas de compression) : la bibliothèque refuse Deflate niveau 0.
    let mut opts: FileOptions<'_, '_, ()> = if level == Some(0) {
        SimpleFileOptions::default().compression_method(CompressionMethod::Stored)
    } else {
        SimpleFileOptions::default()
            .compression_method(CompressionMethod::Deflated)
            .compression_level(level.map(|l| i64::from(l.min(9))))
    };
    if let Some(p) = non_empty(pw) {
        opts = opts.with_aes_encryption(AesMode::Aes256, p.expose());
    }
    let mut count = 0;
    for p in inputs {
        let name = p
            .file_name()
            .ok_or(Error::Archive("entrée sans nom".into()))?
            .to_string_lossy()
            .into_owned();
        if let Err(e) = add_path(&mut zw, p, &name, opts, smart, &mut count) {
            let _ = crate::cancel::suspended(|| zw.finish()); // évite le message « failed to finalize » de ZipWriter::drop
            return Err(e);
        }
    }
    zw.finish().map_err(zerr)?;
    Ok(count)
}

/// Copie `r` vers `w` en refusant de dépasser `budget` octets (anti zip-bomb).
fn copy_limited<R: Read, W: Write>(r: &mut R, w: &mut W, budget: u64) -> Result<u64> {
    let mut buf = [0u8; 64 * 1024];
    let mut total = 0u64;
    loop {
        crate::cancel::check()?;
        let n = r.read(&mut buf)?;
        if n == 0 {
            return Ok(total);
        }
        total += n as u64;
        if total > budget {
            return Err(Error::LimitExceeded("taille totale (flux réel)"));
        }
        w.write_all(&buf[..n])?;
    }
}

/// Extraction sûre vers `dest` (créé si besoin). N'écrase aucun fichier existant.
pub fn extract(archive: &Path, dest: &Path, limits: &Limits, pw: Option<&Secret>) -> Result<ExtractReport> {
    let pwb = non_empty(pw).map(|p| p.expose().as_bytes());
    let mut ar = ZipArchive::new(File::open(archive)?).map_err(zerr)?;
    limits.check_files(ar.len() as u64)?;
    fs::create_dir_all(dest)?;
    let mut rep = ExtractReport::default();
    // Noms en double : la bibliothèque n'en expose qu'une ; on n'extrait AUCUNE des deux
    // (ambiguïté = attaque possible) et on le signale.
    let mut dups = std::collections::HashSet::new();
    for (n, c) in crate::zip_repair::duplicate_names(archive) {
        rep.rejected.push((n.clone(), format!("{c} entrées de même nom : aucune extraite (ambigu)")));
        dups.insert(n);
    }
    for i in 0..ar.len() {
        crate::cancel::check()?;
        let mut f = ar.by_index_with_options(i, ZipReadOptions::new().password(pwb)).map_err(zerr)?;
        let name = match f.name() {
            Ok(n) => n.into_owned(),
            Err(e) => {
                rep.rejected.push((format!("#{i}"), e.to_string()));
                continue;
            }
        };
        if dups.contains(&name) {
            continue; // déjà signalé
        }
        let rel = match sanitize_entry_path(&name, limits) {
            Ok(p) => p,
            Err(Error::UnsafePath { reason, .. }) => {
                rep.rejected.push((name, reason.to_string()));
                continue;
            }
            Err(e) => return Err(e),
        };
        if f.is_symlink() {
            rep.rejected.push((name, "lien symbolique refusé".into()));
            continue;
        }
        limits.check_ratio(f.compressed_size(), f.size())?;
        let target = dest.join(&rel);
        if f.is_dir() {
            fs::create_dir_all(&target)?;
            continue;
        }
        if let Some(p) = target.parent() {
            fs::create_dir_all(p)?;
        }
        let out = OpenOptions::new().write(true).create_new(true).open(&target);
        let mut out = match out {
            Ok(o) => o,
            Err(e) if e.kind() == io::ErrorKind::AlreadyExists => {
                rep.rejected.push((name, "existe déjà (non écrasé)".into()));
                continue;
            }
            Err(e) => return Err(e.into()),
        };
        let budget = limits.max_total_bytes.saturating_sub(rep.bytes);
        let n = match copy_limited(&mut f, &mut out, budget) {
            Ok(n) => n, // CRC vérifié par zip en fin de flux
            Err(e @ (Error::Cancelled | Error::Io(_))) => {
                // annulation / disque plein : pas de fichier partiel (créé par nous via create_new)
                drop(out);
                let _ = fs::remove_file(&target);
                return Err(e);
            }
            Err(e) => return Err(e),
        };
        rep.bytes += n;
        rep.files += 1;
    }
    Ok(rep)
}

#[derive(Debug, Serialize)]
pub struct TestReport {
    pub entries: usize,
    pub ok: usize,
    pub failed: Vec<(String, String)>,
}

/// Lit chaque entrée jusqu'au bout (CRC vérifié) sans rien écrire.
pub fn test(path: &Path, limits: &Limits, pw: Option<&Secret>) -> Result<TestReport> {
    let pwb = non_empty(pw).map(|p| p.expose().as_bytes());
    let mut ar = ZipArchive::new(File::open(path)?).map_err(zerr)?;
    let mut rep = TestReport { entries: ar.len(), ok: 0, failed: vec![] };
    for (n, c) in crate::zip_repair::duplicate_names(path) {
        rep.failed.push((n, format!("{c} entrées de même nom : une seule est lisible")));
    }
    for i in 0..ar.len() {
        let mut f = match ar.by_index_with_options(i, ZipReadOptions::new().password(pwb)) {
            Ok(f) => f,
            Err(e) if zerr_kind(&e).is_some() => return Err(zerr(e)),
            Err(e) => {
                rep.failed.push((format!("#{i}"), e.to_string()));
                continue;
            }
        };
        let name = f.name().map(|n| n.into_owned()).unwrap_or_else(|_| format!("#{i}"));
        match copy_limited(&mut f, &mut io::sink(), limits.max_total_bytes) {
            Ok(_) => rep.ok += 1,
            Err(e) => rep.failed.push((name, e.to_string())),
        }
    }
    Ok(rep)
}

/// Lit au plus `max` octets d'UNE entrée (aperçu). Rien n'est écrit sur le disque.
/// Renvoie (octets lus, taille totale déclarée).
pub fn preview(path: &Path, name: &str, max: usize, pw: Option<&Secret>) -> Result<(Vec<u8>, u64)> {
    let pwb = non_empty(pw).map(|p| p.expose().as_bytes());
    let mut ar = ZipArchive::new(File::open(path)?).map_err(zerr)?;
    let mut idx = None;
    for i in 0..ar.len() {
        let f = ar.by_index_raw(i).map_err(zerr)?;
        if f.name().map_err(zerr)?.as_ref() == name {
            if idx.is_some() {
                return Err(Error::Archive("entrée ambiguë (nom en double)".into()));
            }
            idx = Some(i);
        }
    }
    let i = idx.ok_or_else(|| Error::Archive(format!("entrée introuvable : {name}")))?;
    let f = ar.by_index_with_options(i, ZipReadOptions::new().password(pwb)).map_err(zerr)?;
    if f.is_dir() {
        return Err(Error::Archive("un dossier n'a pas d'aperçu".into()));
    }
    let size = f.size();
    let mut buf = Vec::new();
    f.take(max as u64).read_to_end(&mut buf)?;
    Ok((buf, size))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn make(dir: &Path, name: &str, files: &[(&str, &[u8])]) -> PathBuf {
        let p = dir.join(name);
        let mut zw = ZipWriter::new(File::create(&p).unwrap());
        let o = SimpleFileOptions::default().compression_method(CompressionMethod::Deflated);
        for (n, d) in files {
            zw.start_file(*n, o).unwrap();
            zw.write_all(d).unwrap();
        }
        zw.finish().unwrap();
        p
    }

    #[test]
    fn roundtrip() {
        let d = tempfile::tempdir().unwrap();
        let src = d.path().join("src");
        fs::create_dir_all(src.join("sub")).unwrap();
        fs::write(src.join("a.txt"), b"bonjour").unwrap();
        fs::write(src.join("sub/b.bin"), vec![7u8; 5000]).unwrap();
        let z = d.path().join("o.zip");
        assert_eq!(create(&z, std::slice::from_ref(&src), None).unwrap(), 2);
        assert!(test(&z, &Limits::default(), None).unwrap().failed.is_empty());
        let out = d.path().join("out");
        let r = extract(&z, &out, &Limits::default(), None).unwrap();
        assert_eq!(r.files, 2);
        assert_eq!(fs::read(out.join("src/a.txt")).unwrap(), b"bonjour");
        assert_eq!(fs::read(out.join("src/sub/b.bin")).unwrap(), vec![7u8; 5000]);
    }

    #[test]
    fn rejects_traversal_and_keeps_going() {
        let d = tempfile::tempdir().unwrap();
        let z = make(d.path(), "h.zip", &[("../evil.txt", b"x"), ("/abs.txt", b"x"), ("ok.txt", b"y")]);
        let out = d.path().join("out");
        let r = extract(&z, &out, &Limits::default(), None).unwrap();
        assert_eq!(r.files, 1);
        assert_eq!(r.rejected.len(), 2);
        assert!(!d.path().join("evil.txt").exists());
        assert!(out.join("ok.txt").exists());
    }

    #[test]
    fn bomb_is_refused() {
        let d = tempfile::tempdir().unwrap();
        let z = make(d.path(), "b.zip", &[("z.bin", &vec![0u8; 4 * 1024 * 1024])]);
        let r = extract(&z, &d.path().join("o"), &Limits::default(), None);
        assert!(matches!(r, Err(Error::LimitExceeded(_))));
    }

    #[test]
    fn duplicate_names_are_reported() {
        let d = tempfile::tempdir().unwrap();
        let p = d.path().join("d.zip");
        let mut zw = ZipWriter::new(File::create(&p).unwrap());
        let o = SimpleFileOptions::default();
        // l'écrivain refuse les doublons : on écrit dup1/dup2 puis on renomme dans les octets
        for (n, data) in [("dup1", &b"un"[..]), ("dup2", &b"deux"[..])] {
            zw.start_file(n, o).unwrap();
            zw.write_all(data).unwrap();
        }
        zw.finish().unwrap();
        let mut b = fs::read(&p).unwrap();
        for i in 0..b.len() - 4 {
            if &b[i..i + 4] == b"dup2" {
                b[i + 3] = b'1';
            }
        }
        fs::write(&p, b).unwrap();
        let r = extract(&p, &d.path().join("o"), &Limits::default(), None).unwrap();
        assert_eq!(r.rejected.len(), 1, "doublon non signalé : {r:?}");
        assert!(!d.path().join("o/dup1").exists(), "doublon extrait malgré l'ambiguïté");
        assert!(!test(&p, &Limits::default(), None).unwrap().failed.is_empty());
    }

    #[test]
    fn does_not_overwrite() {
        let d = tempfile::tempdir().unwrap();
        let z = make(d.path(), "a.zip", &[("a.txt", b"nouveau")]);
        let out = d.path().join("o");
        fs::create_dir_all(&out).unwrap();
        fs::write(out.join("a.txt"), b"ancien").unwrap();
        let r = extract(&z, &out, &Limits::default(), None).unwrap();
        assert_eq!(r.rejected.len(), 1);
        assert_eq!(fs::read(out.join("a.txt")).unwrap(), b"ancien");
    }

    #[test]
    fn test_detects_crc_error() {
        let d = tempfile::tempdir().unwrap();
        let p = d.path().join("s.zip");
        let mut zw = ZipWriter::new(File::create(&p).unwrap());
        zw.start_file("a.bin", SimpleFileOptions::default().compression_method(CompressionMethod::Stored)).unwrap();
        zw.write_all(&[1u8; 100]).unwrap();
        zw.finish().unwrap();
        let mut b = fs::read(&p).unwrap();
        b[30 + 5 + 10] ^= 0xFF; // un octet de données
        fs::write(&p, b).unwrap();
        let r = test(&p, &Limits::default(), None).unwrap();
        assert_eq!(r.failed.len(), 1);
    }
}
