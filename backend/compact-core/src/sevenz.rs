//! Moteur 7z : création, liste, extraction sûre, test, diagnostic d'en-têtes.
//! Phase 03 : pas de chiffrement (Phase 06), pas de multivolume (Phase 05),
//! pas de réparation 7z (diagnostic seulement, comme prévu par la roadmap).

use crate::zip_repair::Status;
use crate::secret::non_empty;
use crate::{sanitize_entry_path, Error, Limits, Result, Secret};
use serde::Serialize;
use sevenz_rust2::encoder_options::{AesEncoderOptions, Lzma2Options};
use sevenz_rust2::{ArchiveEntry, ArchiveReader, ArchiveWriter, Password};
use std::cell::Cell;
use std::fs::{self, File, OpenOptions};
use std::io::{self, Read, Write};
use std::path::{Path, PathBuf};

fn e7(e: sevenz_rust2::Error) -> Error {
    match e {
        sevenz_rust2::Error::PasswordRequired => Error::PasswordRequired,
        sevenz_rust2::Error::MaybeBadPassword(_) => Error::WrongPassword,
        other => Error::Archive(other.to_string()),
    }
}

fn pwd(pw: Option<&Secret>) -> Password {
    non_empty(pw).map(|p| Password::new(p.expose())).unwrap_or_else(Password::empty)
}

#[derive(Debug, Serialize)]
pub struct SevenZEntry {
    pub name: String,
    pub size: u64,
    pub is_dir: bool,
}

pub fn list(path: &Path, pw: Option<&Secret>) -> Result<Vec<SevenZEntry>> {
    let r = ArchiveReader::open(path, pwd(pw)).map_err(e7)?;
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
pub fn create(out: &Path, inputs: &[PathBuf], pw: Option<&Secret>) -> Result<u64> {
    create_opts(out, inputs, pw, None)
}

/// Comme `create`, avec niveau LZMA2 (0-9, défaut 6).
pub fn create_opts(out: &Path, inputs: &[PathBuf], pw: Option<&Secret>, level: Option<u8>) -> Result<u64> {
    let lvl = u32::from(level.unwrap_or(6).min(9));
    let f = OpenOptions::new().write(true).read(true).create_new(true).open(out)?;
    let r = create_inner(f, inputs, pw, level, lvl);
    if r.is_err() {
        let _ = fs::remove_file(out); // archive partielle (erreur, disque plein, annulation)
    }
    r.map_err(crate::cancel::map_io)
}

fn create_inner(f: File, inputs: &[PathBuf], pw: Option<&Secret>, level: Option<u8>, lvl: u32) -> Result<u64> {
    let mut w = ArchiveWriter::new(crate::cancel::CancelWriter(f)).map_err(e7)?;
    if let Some(p) = non_empty(pw) {
        // AES-256 + LZMA2 ; l'en-tête est chiffré (noms de fichiers masqués).
        w.set_content_methods(vec![
            AesEncoderOptions::new(Password::new(p.expose())).into(),
            Lzma2Options::from_level(lvl).into(),
        ]);
    } else if level.is_some() {
        w.set_content_methods(vec![Lzma2Options::from_level(lvl).into()]);
    }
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

/// Écrivain qui note si l'échec vient de l'ÉCRITURE (disque) et non du décodage.
struct FlagWriter<'a, W: Write> {
    w: W,
    failed: &'a Cell<bool>,
}
impl<W: Write> Write for FlagWriter<'_, W> {
    fn write(&mut self, b: &[u8]) -> io::Result<usize> {
        self.w.write(b).inspect_err(|_| self.failed.set(true))
    }
    fn flush(&mut self) -> io::Result<()> {
        self.w.flush().inspect_err(|_| self.failed.set(true))
    }
}

/// Extraction sûre (mêmes garanties que le ZIP).
pub fn extract(archive: &Path, dest: &Path, limits: &Limits, pw: Option<&Secret>) -> Result<SevenZExtract> {
    let mut rd = ArchiveReader::open(archive, pwd(pw)).map_err(e7)?;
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
        let write_failed = Cell::new(false);
        let mut fw = FlagWriter { w: &mut out, failed: &write_failed };
        match copy_limited(reader, &mut fw, budget) {
            Ok(n) => {
                rep.bytes += n;
                rep.files += 1;
                Ok(true)
            }
            Err(e) => {
                // ne jamais laisser un fichier partiel/illisible
                drop(out);
                let _ = fs::remove_file(&target);
                match e {
                    // échec de LECTURE/décodage : la bibliothèque le requalifie en mot de passe
                    // incorrect si l'archive est chiffrée.
                    Error::Io(ioe) if !write_failed.get() => Err(ioe.into()),
                    other => {
                        fatal = Some(other);
                        Ok(false)
                    }
                }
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
pub fn test(path: &Path, limits: &Limits, pw: Option<&Secret>) -> Result<SevenZTest> {
    let mut rd = match ArchiveReader::open(path, pwd(pw)) {
        Ok(r) => r,
        Err(e) => match e7(e) {
            // mot de passe absent/incorrect : erreur distincte, pas « archive corrompue »
            pe @ (Error::PasswordRequired | Error::WrongPassword) => return Err(pe),
            other => return Ok(SevenZTest { ok: false, error: Some(other.to_string()), files_read: 0 }),
        },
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
        Err(sevenz_rust2::Error::MaybeBadPassword(_)) => return Err(Error::WrongPassword),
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
pub fn diagnose(path: &Path, limits: &Limits, pw: Option<&Secret>) -> Result<SevenZDiagnosis> {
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
        let t = test(path, limits, pw)?;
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

// ----------------------------- récupération / réparation --------------------
#[derive(Debug, Serialize)]
pub struct SevenZRepair {
    pub written: usize,
    pub skipped: Vec<(String, String)>,
    /// L'archive reconstruite a été rouverte et décodée (CRC) avec succès.
    pub output_verified: bool,
    pub overall: Status,
}

/// Fichier plus gros que cela : non récupéré (la lecture individuelle se fait en mémoire).
const MAX_FILE_MEM: u64 = 512 * 1024 * 1024;
/// Après un échec de lecture séquentielle, nombre maximal de fichiers retentés un par un.
const MAX_RETRIES: usize = 500;

/// Reconstruit une nouvelle archive 7z avec les seuls fichiers dont le CRC a été vérifié.
/// Exige un en-tête lisible (sinon `Unrecoverable`). Dans un bloc solide, tout ce qui suit
/// le point de corruption est perdu. L'original n'est jamais modifié ; `dst` ne doit pas exister.
pub fn repair(src: &Path, dst: &Path, limits: &Limits, pw: Option<&Secret>) -> Result<SevenZRepair> {
    if dst.exists() {
        return Err(Error::Archive("la destination existe déjà (jamais écrasée)".into()));
    }
    let mut rd = match ArchiveReader::open(src, pwd(pw)) {
        Ok(r) => r,
        Err(e) => {
            return Ok(SevenZRepair {
                written: 0,
                skipped: vec![("(archive)".into(), format!("en-tête illisible, récupération impossible : {e}"))],
                output_verified: false,
                overall: Status::Unrecoverable,
            })
        }
    };
    limits.check_files(rd.archive().files.len() as u64)?;
    let stage = tempfile::tempdir()?;
    let mut skipped: Vec<(String, String)> = Vec::new();
    let mut done = std::collections::HashSet::<String>::new();
    let mut total = 0u64;
    let mut files_total = 0usize;
    let mut staged_bytes = 0u64;

    // Passe 1 : lecture séquentielle (rapide, un seul décodage par bloc).
    let mut failed_at: Option<String> = None;
    let res = rd.for_each_entries(|entry, reader| {
        let name = entry.name().to_string();
        let Ok(rel) = sanitize_entry_path(name.trim_end_matches('/'), limits) else {
            skipped.push((name, "chemin dangereux ignoré".into()));
            let _ = io::copy(reader, &mut io::sink());
            return Ok(true);
        };
        let target = stage.path().join(&rel);
        if entry.is_directory() {
            fs::create_dir_all(&target)?;
            return Ok(true);
        }
        files_total += 1;
        if let Some(p) = target.parent() {
            fs::create_dir_all(p)?;
        }
        let Ok(mut out) = OpenOptions::new().write(true).create_new(true).open(&target) else {
            skipped.push((name, "nom en double ignoré".into()));
            let _ = io::copy(reader, &mut io::sink());
            return Ok(true);
        };
        match copy_limited(reader, &mut out, limits.max_total_bytes.saturating_sub(staged_bytes)) {
            Ok(n) => {
                staged_bytes += n;
                total += 1;
                done.insert(name);
                Ok(true)
            }
            Err(e) => {
                drop(out);
                let _ = fs::remove_file(&target);
                failed_at = Some(name);
                Err(io::Error::other(e.to_string()).into())
            }
        }
    });
    let pass1_err = res.err().map(|e| e.to_string());

    // Passe 2 : après une erreur, retente les fichiers restants un par un
    // (les fichiers d'autres blocs ou non solides restent récupérables).
    if let Some(msg) = &pass1_err {
        if let Some(f) = &failed_at {
            skipped.push((f.clone(), format!("données corrompues : {msg}")));
        }
        let entries: Vec<(String, u64, bool)> =
            rd.archive().files.iter().map(|e| (e.name().to_string(), e.size(), e.is_directory())).collect();
        let mut tries = 0usize;
        for (name, size, is_dir) in entries {
            if is_dir || done.contains(&name) || failed_at.as_deref() == Some(name.as_str()) || skipped.iter().any(|s| s.0 == name) {
                continue;
            }
            files_total += 1;
            if size > MAX_FILE_MEM {
                skipped.push((name, "trop gros pour la récupération individuelle".into()));
                continue;
            }
            if tries >= MAX_RETRIES {
                skipped.push((name, "non retenté (trop de fichiers après la corruption)".into()));
                continue;
            }
            tries += 1;
            let Ok(rel) = sanitize_entry_path(name.trim_end_matches('/'), limits) else {
                skipped.push((name, "chemin dangereux ignoré".into()));
                continue;
            };
            match rd.read_file(&name) {
                Ok(data) if staged_bytes + data.len() as u64 <= limits.max_total_bytes => {
                    let target = stage.path().join(&rel);
                    if let Some(p) = target.parent() {
                        fs::create_dir_all(p)?;
                    }
                    match OpenOptions::new().write(true).create_new(true).open(&target) {
                        Ok(mut o) => {
                            o.write_all(&data)?;
                            staged_bytes += data.len() as u64;
                            total += 1;
                            done.insert(name);
                        }
                        Err(_) => skipped.push((name, "nom en double ignoré".into())),
                    }
                }
                Ok(_) => skipped.push((name, "limite de taille totale".into())),
                Err(e) => skipped.push((name, format!("non récupérable : {e}"))),
            }
        }
    }

    if total == 0 {
        return Ok(SevenZRepair { written: 0, skipped, output_verified: false, overall: Status::Unrecoverable });
    }
    let mut inputs: Vec<PathBuf> = fs::read_dir(stage.path())?.map(|e| e.map(|e| e.path())).collect::<io::Result<_>>()?;
    inputs.sort();
    if let Err(e) = create(dst, &inputs, pw) {
        let _ = fs::remove_file(dst);
        return Err(e);
    }
    let verified = test(dst, limits, pw).map(|t| t.ok && t.files_read as usize == total as usize).unwrap_or(false);
    let overall = if verified && pass1_err.is_none() && skipped.is_empty() && total as usize == files_total {
        Status::Intact
    } else if verified {
        Status::PartiallyRecovered
    } else {
        Status::RecoveredUnverified
    };
    Ok(SevenZRepair { written: total as usize, skipped, output_verified: verified, overall })
}

/// Lit au plus `max` octets d'UNE entrée (aperçu), sans rien écrire. (octets, taille déclarée)
pub fn preview(path: &Path, name: &str, max: usize, pw: Option<&Secret>) -> Result<(Vec<u8>, u64)> {
    let mut rd = ArchiveReader::open(path, pwd(pw)).map_err(e7)?;
    let mut found: Option<(Vec<u8>, u64)> = None;
    let res = rd.for_each_entries(|entry, r| {
        if entry.name() != name {
            // flux suivant du bloc solide : il faut le consommer pour rester synchronisé
            if !entry.is_directory() {
                io::copy(r, &mut io::sink())?;
            }
            return Ok(true);
        }
        if entry.is_directory() {
            return Ok(false);
        }
        let mut buf = Vec::new();
        r.take(max as u64).read_to_end(&mut buf)?;
        found = Some((buf, entry.size()));
        Ok(false)
    });
    if found.is_none() {
        res.map_err(e7)?;
    }
    found.ok_or_else(|| Error::Archive(format!("fichier introuvable : {name}")))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn repair_recovers_intact_files_around_corruption() {
        let d = tempfile::tempdir().unwrap();
        let s = d.path().join("src");
        fs::create_dir_all(&s).unwrap();
        // contenu peu compressible et distinct, pour que chaque fichier occupe sa zone du flux
        let mk = |seed: u32| -> Vec<u8> {
            let mut x = seed;
            (0..9000).map(|_| { x = x.wrapping_mul(1664525).wrapping_add(1013904223); (x >> 24) as u8 }).collect()
        };
        for i in 0..4u32 {
            fs::write(s.join(format!("f{i}.bin")), mk(i + 1)).unwrap();
        }
        let z = d.path().join("o.7z");
        create(&z, std::slice::from_ref(&s), None).unwrap();
        // corrompt le milieu des données (après l'en-tête de départ, avant l'en-tête final)
        let mut b = fs::read(&z).unwrap();
        let mid = 32 + 9000 * 2 + 4000;
        for x in &mut b[mid..mid + 64] {
            *x ^= 0xFF;
        }
        fs::write(&z, &b).unwrap();
        let before = fs::read(&z).unwrap();
        assert!(!test(&z, &Limits::default(), None).unwrap().ok);
        let out = d.path().join("fixed.7z");
        let r = repair(&z, &out, &Limits::default(), None).unwrap();
        assert!(r.written >= 1 && r.written < 4, "{r:?}");
        assert!(r.output_verified, "{r:?}");
        assert_eq!(r.overall, Status::PartiallyRecovered);
        assert_eq!(fs::read(&z).unwrap(), before, "original modifié");
        // les fichiers récupérés sont identiques aux sources
        let x = d.path().join("x");
        extract(&out, &x, &Limits::default(), None).unwrap();
        for e in fs::read_dir(x.join("src")).unwrap() {
            let e = e.unwrap();
            assert_eq!(fs::read(e.path()).unwrap(), fs::read(s.join(e.file_name())).unwrap());
        }
        assert!(repair(&z, &out, &Limits::default(), None).is_err(), "ne doit pas écraser");
    }

    #[test]
    fn repair_header_garbage_is_unrecoverable_and_creates_nothing() {
        let d = tempfile::tempdir().unwrap();
        let z = d.path().join("g.7z");
        fs::write(&z, vec![7u8; 400]).unwrap();
        let out = d.path().join("o.7z");
        let r = repair(&z, &out, &Limits::default(), None).unwrap();
        assert_eq!(r.overall, Status::Unrecoverable);
        assert!(!out.exists());
    }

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
        assert_eq!(create(&z, &[s], None).unwrap(), 2);
        assert_eq!(diagnose(&z, &Limits::default(), None).unwrap().overall, Status::Intact);
        let out = d.path().join("out");
        let r = extract(&z, &out, &Limits::default(), None).unwrap();
        assert_eq!(r.files, 2);
        assert_eq!(fs::read(out.join("src/a.txt")).unwrap(), b"bonjour 7z");
        assert_eq!(fs::read(out.join("src/sub/b.bin")).unwrap(), vec![9u8; 20000]);
    }

    #[test]
    fn detects_header_damage() {
        let d = tempfile::tempdir().unwrap();
        let z = d.path().join("o.7z");
        create(&z, &[src(d.path())], None).unwrap();
        let orig = fs::read(&z).unwrap();

        let mut b = orig.clone();
        b[12..32].fill(0xFF); // en-tête de départ
        fs::write(&z, &b).unwrap();
        let g = diagnose(&z, &Limits::default(), None).unwrap();
        assert!(!g.start_header_crc_ok && g.overall == Status::Corrupted);

        fs::write(&z, &orig[..orig.len() * 6 / 10]).unwrap(); // tronquée
        let g = diagnose(&z, &Limits::default(), None).unwrap();
        assert!(!g.next_header_in_bounds || !g.start_header_crc_ok || !g.next_header_crc_ok);
        assert_ne!(g.overall, Status::Intact);
    }

    #[test]
    fn garbage_is_unrecoverable() {
        let d = tempfile::tempdir().unwrap();
        let z = d.path().join("g.7z");
        fs::write(&z, vec![1u8; 500]).unwrap();
        assert_eq!(diagnose(&z, &Limits::default(), None).unwrap().overall, Status::Unrecoverable);
    }
}
