//! TAR, TAR.GZ, TAR.XZ et flux simples GZIP / XZ : liste, extraction sûre, test, création.
//! Mêmes garanties que le ZIP : chemins validés, seuls fichiers et dossiers extraits
//! (liens, périphériques, FIFO refusés), aucun écrasement, limites sur le flux réel.
//! Limite connue : un TAR sans marque `ustar` (v7 ancien) est lu comme flux simple.

use crate::zip_engine::{EntryInfo, ExtractReport, TestReport};
use crate::{detect, sanitize_entry_path, Error, Format, Limits, Result};
use flate2::read::GzDecoder;
use flate2::write::GzEncoder;
use flate2::Compression;
use liblzma::read::XzDecoder;
use liblzma::write::XzEncoder;
use std::fs::{self, File, OpenOptions};
use std::io::{self, Cursor, Read, Write};
use std::path::{Path, PathBuf};
use tar::{Archive, Builder, EntryType};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Codec {
    Plain,
    Gzip,
    Xz,
}

fn terr(e: impl std::fmt::Display) -> Error {
    Error::Archive(e.to_string())
}

struct Opened {
    reader: Box<dyn Read>,
    codec: Codec,
    is_tar: bool,
    file_len: u64,
}

fn open(path: &Path) -> Result<Opened> {
    let codec = match detect(path)? {
        Format::Tar => Codec::Plain,
        Format::Gzip => Codec::Gzip,
        Format::Xz => Codec::Xz,
        _ => return Err(Error::UnknownFormat),
    };
    let f = File::open(path)?;
    let file_len = f.metadata()?.len();
    let mut r: Box<dyn Read> = match codec {
        Codec::Plain => Box::new(f),
        Codec::Gzip => Box::new(GzDecoder::new(f)),
        Codec::Xz => Box::new(XzDecoder::new_multi_decoder(f)),
    };
    let mut head = Vec::with_capacity(512);
    (&mut r).take(512).read_to_end(&mut head)?;
    let is_tar = head.len() >= 262 && &head[257..262] == b"ustar";
    Ok(Opened { reader: Box::new(Cursor::new(head).chain(r)), codec, is_tar, file_len })
}

/// Vrai si le fichier (TAR, TAR.GZ, TAR.XZ) contient un TAR ; faux pour un flux simple.
pub fn is_tar(path: &Path) -> Result<bool> {
    Ok(open(path)?.is_tar)
}

/// Budget d'octets décompressés : borné par la taille max ET par le rapport de compression.
fn budget(o: &Opened, l: &Limits) -> u64 {
    if o.codec == Codec::Plain {
        l.max_total_bytes
    } else {
        l.max_total_bytes.min(o.file_len.saturating_mul(l.max_ratio).max(1 << 20))
    }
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
            return Err(Error::LimitExceeded("taille totale ou rapport de compression (flux réel)"));
        }
        w.write_all(&buf[..n])?;
    }
}

/// Lit la fin du flux compressé après le marqueur de fin de TAR : c'est là que gzip (CRC32 + taille)
/// et xz vérifient leur somme de contrôle. Sans cela, un TAR.GZ dont les DONNÉES sont altérées passerait pour intact.
fn drain_trailer(reader: Box<dyn Read>, left: u64) -> Result<()> {
    let mut r = reader;
    copy_limited(&mut r, &mut io::sink(), left.max(1 << 20)).map(|_| ())
}

/// Nom du fichier de sortie d'un flux simple : retire .gz/.xz, sinon ajoute ".out".
fn stream_name(path: &Path, codec: Codec) -> String {
    let n = path.file_name().map(|s| s.to_string_lossy().into_owned()).unwrap_or_else(|| "flux".into());
    let ext = match codec {
        Codec::Gzip => ".gz",
        Codec::Xz => ".xz",
        Codec::Plain => "",
    };
    match n.strip_suffix(ext) {
        Some(b) if !b.is_empty() && !ext.is_empty() => b.to_string(),
        _ => format!("{n}.out"),
    }
}

pub fn list(path: &Path) -> Result<Vec<EntryInfo>> {
    let o = open(path)?;
    if !o.is_tar {
        let mut n = 0u64;
        let mut r = o.reader;
        n += io::copy(&mut r, &mut io::sink())?;
        return Ok(vec![EntryInfo { name: stream_name(path, o.codec), size: n, compressed: o.file_len, is_dir: false }]);
    }
    let mut ar = Archive::new(o.reader);
    let mut out = Vec::new();
    for e in ar.entries().map_err(terr)? {
        let e = e.map_err(terr)?;
        out.push(EntryInfo {
            name: String::from_utf8_lossy(&e.path_bytes()).into_owned(),
            size: e.header().size().unwrap_or(0),
            compressed: 0,
            is_dir: e.header().entry_type() == EntryType::Directory,
        });
    }
    Ok(out)
}

/// Extraction sûre vers `dest`.
pub fn extract(path: &Path, dest: &Path, limits: &Limits) -> Result<ExtractReport> {
    let o = open(path)?;
    let total_budget = budget(&o, limits);
    fs::create_dir_all(dest)?;
    let mut rep = ExtractReport::default();
    if !o.is_tar {
        let name = stream_name(path, o.codec);
        let target = dest.join(&name);
        let mut out = OpenOptions::new().write(true).create_new(true).open(&target).map_err(|e| {
            if e.kind() == io::ErrorKind::AlreadyExists {
                Error::Archive(format!("{name} existe déjà (non écrasé)"))
            } else {
                e.into()
            }
        })?;
        let mut r = o.reader;
        let n = copy_limited(&mut r, &mut out, total_budget)?;
        rep.files = 1;
        rep.bytes = n;
        return Ok(rep);
    }
    let mut ar = Archive::new(o.reader);
    let mut count = 0u64;
    for e in ar.entries().map_err(terr)? {
        crate::cancel::check()?;
        let mut e = e.map_err(terr)?;
        count += 1;
        limits.check_files(count)?;
        let name = String::from_utf8_lossy(&e.path_bytes()).into_owned();
        let kind = e.header().entry_type();
        let rel = match sanitize_entry_path(name.trim_end_matches('/'), limits) {
            Ok(p) => p,
            Err(Error::UnsafePath { reason, .. }) => {
                rep.rejected.push((name, reason.to_string()));
                continue;
            }
            Err(er) => return Err(er),
        };
        let target = dest.join(&rel);
        match kind {
            EntryType::Directory => {
                fs::create_dir_all(&target)?;
            }
            EntryType::Regular | EntryType::Continuous => {
                if let Some(p) = target.parent() {
                    fs::create_dir_all(p)?;
                }
                let out = OpenOptions::new().write(true).create_new(true).open(&target);
                let mut out = match out {
                    Ok(f) => f,
                    Err(er) if er.kind() == io::ErrorKind::AlreadyExists => {
                        rep.rejected.push((name, "existe déjà (non écrasé)".into()));
                        continue;
                    }
                    Err(er) => return Err(er.into()),
                };
                let left = total_budget.saturating_sub(rep.bytes);
                match copy_limited(&mut e, &mut out, left) {
                    Ok(n) => rep.bytes += n,
                    Err(er @ (Error::Cancelled | Error::Io(_))) => {
                        drop(out);
                        let _ = fs::remove_file(&target);
                        return Err(er);
                    }
                    Err(er) => return Err(er),
                }
                rep.files += 1;
            }
            other => rep.rejected.push((name, format!("type d'entrée refusé : {other:?}"))),
        }
    }
    // somme de contrôle de fin de flux (gzip/xz) : une altération des données y est détectée.
    // En cas d'échec les fichiers déjà écrits ne sont PAS dignes de confiance (erreur renvoyée).
    drain_trailer(ar.into_inner(), total_budget.saturating_sub(rep.bytes))
        .map_err(|e| Error::Archive(format!("somme de contrôle de fin de flux invalide, contenu extrait à ne pas utiliser : {e}")))?;
    Ok(rep)
}

/// Faux pour un TAR brut : le format n'a AUCUNE somme de contrôle des données (seuls les en-têtes en ont une).
pub fn has_data_checksum(path: &Path) -> Result<bool> {
    Ok(open(path)?.codec != Codec::Plain)
}

/// Lit tout le flux (CRC gzip/xz vérifiés en fin de flux) sans rien écrire.
pub fn test(path: &Path, limits: &Limits) -> Result<TestReport> {
    let o = open(path)?;
    let b = budget(&o, limits);
    let mut rep = TestReport { entries: 0, ok: 0, failed: vec![] };
    if !o.is_tar {
        rep.entries = 1;
        let mut r = o.reader;
        match copy_limited(&mut r, &mut io::sink(), b) {
            Ok(_) => rep.ok = 1,
            Err(e) => rep.failed.push((stream_name(path, o.codec), e.to_string())),
        }
        return Ok(rep);
    }
    let mut ar = Archive::new(o.reader);
    let entries = match ar.entries() {
        Ok(e) => e,
        Err(e) => {
            rep.failed.push(("(en-tête)".into(), e.to_string()));
            return Ok(rep);
        }
    };
    let mut used = 0u64;
    let mut complete = true;
    for e in entries {
        rep.entries += 1;
        let mut e = match e {
            Ok(e) => e,
            Err(er) => {
                rep.failed.push((format!("#{}", rep.entries), er.to_string()));
                complete = false;
                break; // flux illisible : la suite est perdue
            }
        };
        let name = String::from_utf8_lossy(&e.path_bytes()).into_owned();
        match copy_limited(&mut e, &mut io::sink(), b.saturating_sub(used)) {
            Ok(n) => {
                used += n;
                rep.ok += 1;
            }
            Err(er) => {
                rep.failed.push((name, er.to_string()));
                complete = false;
                break;
            }
        }
    }
    if complete {
        // fin de flux : somme de contrôle gzip/xz (aucune pour un TAR brut : voir `has_data_checksum`)
        if let Err(er) = drain_trailer(ar.into_inner(), b.saturating_sub(used)) {
            rep.failed.push(("(fin de flux : somme de contrôle)".into(), er.to_string()));
        }
    }
    Ok(rep)
}

fn add_all<W: Write>(b: &mut Builder<W>, full: &Path, name: &str, n: &mut u64) -> Result<()> {
    let meta = fs::symlink_metadata(full)?;
    if meta.file_type().is_symlink() {
        return Ok(()); // jamais suivi ni archivé
    }
    if meta.is_dir() {
        b.append_dir(name, full)?;
        let mut kids: Vec<_> = fs::read_dir(full)?.collect::<io::Result<_>>()?;
        kids.sort_by_key(|e| e.file_name());
        for k in kids {
            add_all(b, &k.path(), &format!("{name}/{}", k.file_name().to_string_lossy()), n)?;
        }
    } else {
        b.append_path_with_name(full, name)?;
        *n += 1;
    }
    Ok(())
}

fn build<W: Write>(w: W, inputs: &[PathBuf]) -> Result<(W, u64)> {
    let mut b = Builder::new(w);
    b.follow_symlinks(false);
    let mut n = 0;
    for p in inputs {
        let name = p.file_name().ok_or(Error::Archive("entrée sans nom".into()))?.to_string_lossy().into_owned();
        add_all(&mut b, p, &name, &mut n)?;
    }
    Ok((b.into_inner()?, n))
}

/// Crée un TAR (éventuellement .gz / .xz). `out` ne doit pas exister.
pub fn create(out: &Path, inputs: &[PathBuf], codec: Codec) -> Result<u64> {
    create_opts(out, inputs, codec, None)
}

/// Comme `create`, avec niveau 0-9 (défaut 6).
pub fn create_opts(out: &Path, inputs: &[PathBuf], codec: Codec, level: Option<u8>) -> Result<u64> {
    let lvl = u32::from(level.unwrap_or(6).min(9));
    let f = OpenOptions::new().write(true).create_new(true).open(out)?;
    let r = create_inner(f, inputs, codec, lvl);
    if r.is_err() {
        let _ = fs::remove_file(out); // archive partielle (erreur, disque plein, annulation)
    }
    r.map_err(crate::cancel::map_io)
}

fn create_inner(f: File, inputs: &[PathBuf], codec: Codec, lvl: u32) -> Result<u64> {
    let f = crate::cancel::CancelWriter(f);
    Ok(match codec {
        Codec::Plain => build(f, inputs)?.1,
        Codec::Gzip => {
            let (e, n) = build(GzEncoder::new(f, Compression::new(lvl)), inputs)?;
            e.finish()?;
            n
        }
        Codec::Xz => {
            let (e, n) = build(XzEncoder::new(f, lvl), inputs)?;
            e.finish()?;
            n
        }
    })
}

/// Lit au plus `max` octets d'UNE entrée (aperçu), sans rien écrire. (octets, taille déclarée)
pub fn preview(path: &Path, name: &str, max: usize) -> Result<(Vec<u8>, u64)> {
    let o = open(path)?;
    if !o.is_tar {
        let mut buf = Vec::new();
        o.reader.take(max as u64).read_to_end(&mut buf)?;
        return Ok((buf, 0));
    }
    let mut ar = Archive::new(o.reader);
    for e in ar.entries().map_err(terr)? {
        let mut e = e.map_err(terr)?;
        if String::from_utf8_lossy(&e.path_bytes()) == name {
            if e.header().entry_type() != EntryType::Regular {
                return Err(Error::Archive("seuls les fichiers ont un aperçu".into()));
            }
            let size = e.header().size().unwrap_or(0);
            let mut buf = Vec::new();
            (&mut e).take(max as u64).read_to_end(&mut buf)?;
            return Ok((buf, size));
        }
    }
    Err(Error::Archive(format!("entrée introuvable : {name}")))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn src(d: &Path) -> PathBuf {
        let s = d.join("src");
        fs::create_dir_all(s.join("sub")).unwrap();
        fs::write(s.join("a.txt"), b"bonjour").unwrap();
        fs::write(s.join("sub/b.bin"), vec![5u8; 30000]).unwrap();
        s
    }

    #[test]
    fn roundtrip_all_codecs() {
        for (codec, ext) in [(Codec::Plain, "tar"), (Codec::Gzip, "tar.gz"), (Codec::Xz, "tar.xz")] {
            let d = tempfile::tempdir().unwrap();
            let z = d.path().join(format!("o.{ext}"));
            assert_eq!(create(&z, &[src(d.path())], codec).unwrap(), 2, "{ext}");
            assert!(test(&z, &Limits::default()).unwrap().failed.is_empty(), "{ext}");
            let out = d.path().join("out");
            let r = extract(&z, &out, &Limits::default()).unwrap();
            assert_eq!(r.files, 2, "{ext}");
            assert_eq!(fs::read(out.join("src/a.txt")).unwrap(), b"bonjour");
            assert_eq!(fs::read(out.join("src/sub/b.bin")).unwrap(), vec![5u8; 30000]);
            assert_eq!(list(&z).unwrap().len(), 4, "{ext}"); // 2 dossiers + 2 fichiers
        }
    }

    #[test]
    fn single_stream_gzip_and_xz() {
        let d = tempfile::tempdir().unwrap();
        let data = b"flux simple ".repeat(500);
        let g = d.path().join("f.txt.gz");
        let mut e = GzEncoder::new(File::create(&g).unwrap(), Compression::default());
        e.write_all(&data).unwrap();
        e.finish().unwrap();
        let x = d.path().join("f.txt.xz");
        let mut e = XzEncoder::new(File::create(&x).unwrap(), 6);
        e.write_all(&data).unwrap();
        e.finish().unwrap();
        for p in [g, x] {
            assert!(test(&p, &Limits::default()).unwrap().failed.is_empty());
            let out = d.path().join(format!("o_{}", p.extension().unwrap().to_string_lossy()));
            let r = extract(&p, &out, &Limits::default()).unwrap();
            assert_eq!(r.files, 1);
            assert_eq!(fs::read(out.join("f.txt")).unwrap(), data);
        }
    }

    #[test]
    fn hostile_entries_refused() {
        let d = tempfile::tempdir().unwrap();
        let p = d.path().join("h.tar");
        let mut b = Builder::new(File::create(&p).unwrap());
        for (n, ty, data) in [
            ("../evil.txt", EntryType::Regular, &b"x"[..]),
            ("lien", EntryType::Symlink, &b""[..]),
            ("ok.txt", EntryType::Regular, &b"y"[..]),
        ] {
            let mut h = tar::Header::new_ustar();
            h.set_entry_type(ty);
            h.set_size(data.len() as u64);
            h.set_mode(0o644);
            if ty == EntryType::Symlink {
                h.set_link_name("/etc/passwd").unwrap();
            }
            // set_path refuse '..' : on écrit le nom brut dans l'en-tête
            h.as_old_mut().name[..n.len()].copy_from_slice(n.as_bytes());
            h.set_cksum();
            b.append(&h, data).unwrap();
        }
        b.finish().unwrap();
        let out = d.path().join("out");
        let r = extract(&p, &out, &Limits::default()).unwrap();
        assert_eq!(r.files, 1);
        assert_eq!(r.rejected.len(), 2, "{r:?}");
        assert!(!d.path().join("evil.txt").exists());
        assert!(!out.join("lien").exists());
    }

    #[test]
    fn bomb_and_corruption() {
        let d = tempfile::tempdir().unwrap();
        let z = d.path().join("b.gz");
        let mut e = GzEncoder::new(File::create(&z).unwrap(), Compression::best());
        e.write_all(&vec![0u8; 32 * 1024 * 1024]).unwrap();
        e.finish().unwrap();
        let r = extract(&z, &d.path().join("o"), &Limits::default());
        assert!(matches!(r, Err(Error::LimitExceeded(_))), "{r:?}");

        let g = d.path().join("c.tar.gz");
        create(&g, &[src(d.path())], Codec::Gzip).unwrap();
        let mut b = fs::read(&g).unwrap();
        let n = b.len();
        b[n / 2] ^= 0xFF;
        fs::write(&g, b).unwrap();
        assert!(!test(&g, &Limits::default()).unwrap().failed.is_empty());
    }
}
