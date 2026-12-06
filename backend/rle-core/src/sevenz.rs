//! Moteur 7z : création, liste, extraction sûre, test, diagnostic d'en-têtes.
//! Phase 03 : pas de chiffrement (Phase 06), pas de multivolume (Phase 05),
//! pas de réparation 7z (diagnostic seulement, comme prévu par la roadmap).

use crate::zip_repair::Status;
use crate::{sanitize_entry_path, Error, Limits, Result};
use serde::Serialize;
use sevenz_rust2::{ArchiveEntry, ArchiveReader, ArchiveWriter, Password};
use std::fs::{self, File, OpenOptions};
use std::io::{self, Read, Write};
use std::path::{Path, PathBuf};

fn e7(e: sevenz_rust2::Error) -> Error {
    Error::Archive(e.to_string())
}

#[derive(Debug, Serialize)]
pub struct SevenZEntry {
    pub name: String,
    pub size: u64,
    pub is_dir: bool,
}

pub fn list(path: &Path) -> Result<Vec<SevenZEntry>> {
    let r = ArchiveReader::open(path, Password::empty()).map_err(e7)?;
    Ok(r.archive()
        .files
        .iter()
        .map(|f| SevenZEntry { name: f.name().to_string(), size: f.size(), is_dir: f.is_directory() })
        .collect())
}

fn add<W: Write + io::Seek>(w: &mut ArchiveWriter<W>, full: &Path, name: &str, n: &mut u64) -> Result<()> {
    let meta = fs::symlink_metadata(full)?;
    if meta.file_type().is_symlink() {
        return Ok(()); // liens ni suivis ni archivés
    }
    if meta.is_dir() {
        w.push_archive_entry::<File>(ArchiveEntry::new_directory(name), None).map_err(e7)?;
        let mut kids: Vec<_> = fs::read_dir(full)?.collect::<io::Result<_>>()?;
        kids.sort_by_key(|e| e.file_name());
        for k in kids {
            add(w, &k.path(), &format!("{name}/{}", k.file_name().to_string_lossy()), n)?;
        }
    } else {
        w.push_archive_entry(ArchiveEntry::new_file(name), Some(File::open(full)?)).map_err(e7)?;
        *n += 1;
    }
    Ok(())
}

/// Crée un 7z (LZMA2). `out` ne doit pas exister. Renvoie le nombre de fichiers.
pub fn create(out: &Path, inputs: &[PathBuf]) -> Result<u64> {
    let f = OpenOptions::new().write(true).read(true).create_new(true).open(out)?;
    let mut w = ArchiveWriter::new(f).map_err(e7)?;
    let mut n = 0;
    for p in inputs {
        let name = p.file_name().ok_or(Error::Archive("entrée sans nom".into()))?.to_string_lossy().into_owned();
        add(&mut w, p, &name, &mut n)?;
    }
    w.finish()?;
    Ok(n)
}

#[derive(Debug, Default, Serialize)]
pub struct SevenZExtract {
    pub files: u64,
    pub bytes: u64,
    pub rejected: Vec<(String, String)>,
}

fn copy_limited<R: Read + ?Sized, W: Write>(r: &mut R, w: &mut W, budget: u64) -> Result<u64> {
    let mut buf = [0u8; 64 * 1024];
    let mut total = 0u64;
    loop {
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

/// Extraction sûre (mêmes garanties que le ZIP).
pub fn extract(archive: &Path, dest: &Path, limits: &Limits) -> Result<SevenZExtract> {
    let mut rd = ArchiveReader::open(archive, Password::empty()).map_err(e7)?;
    limits.check_files(rd.archive().files.len() as u64)?;
    fs::create_dir_all(dest)?;
    let mut rep = SevenZExtract::default();
    let mut fatal: Option<Error> = None;
    let res = rd.for_each_entries(|entry, reader| {
        let name = entry.name().to_string();
        let rel = match sanitize_entry_path(name.trim_end_matches('/'), limits) {
            Ok(p) => p,
            Err(Error::UnsafePath { reason, .. }) => {
                rep.rejected.push((name, reason.to_string()));
                return Ok(true);
            }
            Err(e) => {
                fatal = Some(e);
                return Ok(false);
            }
        };
        let target = dest.join(&rel);
        if entry.is_directory() {
            fs::create_dir_all(&target)?;
            return Ok(true);
        }
        if let Some(p) = target.parent() {
            fs::create_dir_all(p)?;
        }
        let mut out = match OpenOptions::new().write(true).create_new(true).open(&target) {
            Ok(o) => o,
            Err(e) if e.kind() == io::ErrorKind::AlreadyExists => {
                rep.rejected.push((name, "existe déjà (non écrasé)".into()));
                // vider le flux pour garder la synchronisation du bloc
                let _ = io::copy(reader, &mut io::sink());
                return Ok(true);
            }
            Err(e) => return Err(e.into()),
        };
        let budget = limits.max_total_bytes.saturating_sub(rep.bytes);
        match copy_limited(reader, &mut out, budget) {
            Ok(n) => {
                rep.bytes += n;
                rep.files += 1;
                Ok(true)
            }
            Err(e) => {
                fatal = Some(e);
                Ok(false)
            }
        }
    });
    if let Some(e) = fatal {
        return Err(e);
    }
    res.map_err(e7)?;
    Ok(rep)
}

#[derive(Debug, Serialize)]
pub struct SevenZTest {
    pub ok: bool,
    pub error: Option<String>,
    pub files_read: u64,
}

/// Décode tout le contenu (CRC vérifiés par la bibliothèque) sans rien écrire.
pub fn test(path: &Path, limits: &Limits) -> Result<SevenZTest> {
    let mut rd = match ArchiveReader::open(path, Password::empty()) {
        Ok(r) => r,
        Err(e) => return Ok(SevenZTest { ok: false, error: Some(e.to_string()), files_read: 0 }),
    };
    let mut n = 0u64;
    let mut total = 0u64;
    let res = rd.for_each_entries(|entry, r| {
        if entry.is_directory() {
            return Ok(true);
        }
        match copy_limited(r, &mut io::sink(), limits.max_total_bytes.saturating_sub(total)) {
            Ok(b) => {
                total += b;
                n += 1;
                Ok(true)
            }
            Err(Error::Io(e)) => Err(e.into()),
            Err(_) => Err(io::Error::other("limite dépassée").into()),
        }
    });
    Ok(match res {
        Ok(()) => SevenZTest { ok: true, error: None, files_read: n },
        Err(e) => SevenZTest { ok: false, error: Some(e.to_string()), files_read: n },
    })
}

// ----------------------------- diagnostic d'en-têtes ------------------------
#[derive(Debug, Serialize)]
pub struct SevenZDiagnosis {
    pub size: u64,
    pub signature_ok: bool,
    pub start_header_crc_ok: bool,
    pub next_header_in_bounds: bool,
    pub next_header_crc_ok: bool,
    pub data_test: Option<SevenZTest>,
    pub issues: Vec<String>,
    pub overall: Status,
}

/// Diagnostic en lecture seule : en-tête de départ, en-tête suivant, puis décodage complet.
/// Aucune réparation 7z n'est tentée (hors périmètre Phase 03).
pub fn diagnose(path: &Path, limits: &Limits) -> Result<SevenZDiagnosis> {
    let b = fs::read(path)?;
    let mut d = SevenZDiagnosis {
        size: b.len() as u64,
        signature_ok: false,
        start_header_crc_ok: false,
        next_header_in_bounds: false,
        next_header_crc_ok: false,
        data_test: None,
        issues: vec![],
        overall: Status::Corrupted,
    };
    if b.len() < 32 || b[..6] != [0x37, 0x7A, 0xBC, 0xAF, 0x27, 0x1C] {
        d.issues.push("signature 7z absente ou fichier < 32 octets".into());
        d.overall = Status::Unrecoverable;
        return Ok(d);
    }
    d.signature_ok = true;
    let u32le = |o: usize| u32::from_le_bytes(b[o..o + 4].try_into().unwrap());
    let u64le = |o: usize| u64::from_le_bytes(b[o..o + 8].try_into().unwrap());
    d.start_header_crc_ok = crc32fast::hash(&b[12..32]) == u32le(8);
    if !d.start_header_crc_ok {
        d.issues.push("CRC de l'en-tête de départ incorrect (en-tête initial corrompu)".into());
    }
    let (off, size, crc) = (u64le(12), u64le(20), u32le(28));
    let end = 32u64.checked_add(off).and_then(|x| x.checked_add(size));
    match end {
        Some(e) if e <= b.len() as u64 => {
            d.next_header_in_bounds = true;
            let h = &b[(32 + off) as usize..e as usize];
            d.next_header_crc_ok = crc32fast::hash(h) == crc;
            if !d.next_header_crc_ok {
                d.issues.push("CRC de l'en-tête suivant incorrect (métadonnées corrompues)".into());
            }
        }
        _ => d.issues.push("en-tête suivant hors du fichier (archive tronquée ?)".into()),
    }
    if d.start_header_crc_ok && d.next_header_in_bounds && d.next_header_crc_ok {
        let t = test(path, limits)?;
        if !t.ok {
            d.issues.push(format!("décodage des données en échec : {}", t.error.clone().unwrap_or_default()));
        }
        d.overall = if t.ok { Status::Intact } else { Status::Corrupted };
        d.data_test = Some(t);
    } else if d.start_header_crc_ok && !d.next_header_in_bounds || !d.start_header_crc_ok || !d.next_header_crc_ok {
        d.overall = Status::Corrupted;
    }
    Ok(d)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn src(dir: &Path) -> PathBuf {
        let s = dir.join("src");
        fs::create_dir_all(s.join("sub")).unwrap();
        fs::write(s.join("a.txt"), b"bonjour 7z").unwrap();
        fs::write(s.join("sub/b.bin"), vec![9u8; 20000]).unwrap();
        s
    }

    #[test]
    fn roundtrip_and_diagnose() {
        let d = tempfile::tempdir().unwrap();
        let s = src(d.path());
        let z = d.path().join("o.7z");
        assert_eq!(create(&z, &[s]).unwrap(), 2);
        assert_eq!(diagnose(&z, &Limits::default()).unwrap().overall, Status::Intact);
        let out = d.path().join("out");
        let r = extract(&z, &out, &Limits::default()).unwrap();
        assert_eq!(r.files, 2);
        assert_eq!(fs::read(out.join("src/a.txt")).unwrap(), b"bonjour 7z");
        assert_eq!(fs::read(out.join("src/sub/b.bin")).unwrap(), vec![9u8; 20000]);
    }

    #[test]
    fn detects_header_damage() {
        let d = tempfile::tempdir().unwrap();
        let z = d.path().join("o.7z");
        create(&z, &[src(d.path())]).unwrap();
        let orig = fs::read(&z).unwrap();

        let mut b = orig.clone();
        b[12..32].fill(0xFF); // en-tête de départ
        fs::write(&z, &b).unwrap();
        let g = diagnose(&z, &Limits::default()).unwrap();
        assert!(!g.start_header_crc_ok && g.overall == Status::Corrupted);

        fs::write(&z, &orig[..orig.len() * 6 / 10]).unwrap(); // tronquée
        let g = diagnose(&z, &Limits::default()).unwrap();
        assert!(!g.next_header_in_bounds || !g.start_header_crc_ok || !g.next_header_crc_ok);
        assert_ne!(g.overall, Status::Intact);
    }

    #[test]
    fn garbage_is_unrecoverable() {
        let d = tempfile::tempdir().unwrap();
        let z = d.path().join("g.7z");
        fs::write(&z, vec![1u8; 500]).unwrap();
        assert_eq!(diagnose(&z, &Limits::default()).unwrap().overall, Status::Unrecoverable);
    }
}
