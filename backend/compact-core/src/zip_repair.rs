//! Diagnostic et réparation ZIP (lecture seule de l'original).
//!
//! Principe : on ne déclare un fichier INTACT que si son CRC32 et sa taille sont
//! confirmés après décompression. Rien n'est inventé : un fichier tronqué ou au CRC
//! faux n'est jamais écrit dans l'archive reconstruite.
//!
//! Limites connues (Phase 03) : archive chargée en mémoire (≤ 2 Gio), méthodes
//! Stored/Deflate seulement, pas de chiffrement, pas de multivolume.

use crate::{sanitize_entry_path, Error, Limits, Result};
use flate2::read::DeflateDecoder;
use serde::Serialize;
use std::collections::HashSet;
use std::fs::{self, OpenOptions};
use std::io::{self, Read, Write};
use std::path::Path;
use zip::write::SimpleFileOptions;
use zip::{CompressionMethod, ZipWriter};

const MAX_MEM: u64 = 2 * 1024 * 1024 * 1024;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub enum Status {
    Intact,
    RecoveredUnverified,
    PartiallyRecovered,
    Corrupted,
    Unrecoverable,
}

#[derive(Debug, Clone, Serialize)]
pub struct FileReport {
    pub name: String,
    pub status: Status,
    pub detail: String,
}

#[derive(Debug, Serialize)]
pub struct Diagnosis {
    pub size: u64,
    /// Répertoire central valide ET signatures locales correctes.
    pub structure_ok: bool,
    pub issues: Vec<String>,
    pub files: Vec<FileReport>,
    pub overall: Status,
    /// Tous les fichiers sont vérifiables malgré une structure endommagée.
    pub fully_recoverable: bool,
}

#[derive(Debug, Serialize)]
pub struct RepairReport {
    pub diagnosis: Diagnosis,
    pub written: usize,
    pub skipped: Vec<(String, String)>,
    /// L'archive reconstruite a été rouverte et testée (CRC) avec succès.
    pub output_verified: bool,
    pub overall: Status,
}

// ------------------------------ lecture binaire -----------------------------
fn sl(b: &[u8], o: usize, n: usize) -> Option<&[u8]> {
    b.get(o..o.checked_add(n)?)
}
fn u16_at(b: &[u8], o: usize) -> Option<u16> {
    sl(b, o, 2).map(|s| u16::from_le_bytes([s[0], s[1]]))
}
fn u32_at(b: &[u8], o: usize) -> Option<u32> {
    sl(b, o, 4).map(|s| u32::from_le_bytes([s[0], s[1], s[2], s[3]]))
}
fn u64_at(b: &[u8], o: usize) -> Option<u64> {
    sl(b, o, 8).map(|s| u64::from_le_bytes(s.try_into().unwrap()))
}

/// Champs ZIP64 (id 0x0001) : ordre fixe taille réelle, taille comprimée, offset.
fn zip64(extra: &[u8], nu: bool, nc: bool, no: bool) -> (Option<u64>, Option<u64>, Option<u64>) {
    let mut p = 0;
    while let (Some(id), Some(sz)) = (u16_at(extra, p), u16_at(extra, p + 2)) {
        let Some(body) = sl(extra, p + 4, sz as usize) else { break };
        if id == 1 {
            let mut q = 0;
            let mut take = |need: bool| {
                if need {
                    let v = u64_at(body, q);
                    q += 8;
                    v
                } else {
                    None
                }
            };
            return (take(nu), take(nc), take(no));
        }
        p += 4 + sz as usize;
    }
    (None, None, None)
}

struct Cand {
    name: String,
    method: u16,
    flags: u16,
    crc: u32,
    csize: u64,
    usize_: u64,
    data_off: u64,
    local_sig_ok: bool,
    unusable: Option<String>,
}

fn find_eocd(b: &[u8]) -> Option<usize> {
    if b.len() < 22 {
        return None;
    }
    let start = b.len().saturating_sub(22 + 65535);
    (start..=b.len() - 22).rev().find(|&i| {
        &b[i..i + 4] == b"PK\x05\x06" && u16_at(b, i + 20).is_some_and(|cl| i + 22 + cl as usize <= b.len())
    })
}

/// Lit le répertoire central. Échoue (avec raison) si absent, tronqué ou corrompu.
fn parse_cd(b: &[u8]) -> std::result::Result<Vec<Cand>, String> {
    let e = find_eocd(b).ok_or("fin de répertoire central (EOCD) introuvable")?;
    let mut total = u16_at(b, e + 10).unwrap() as u64;
    let mut cdsize = u32_at(b, e + 12).unwrap() as u64;
    let mut cdoff = u32_at(b, e + 16).unwrap() as u64;
    if total == 0xFFFF || cdsize == 0xFFFF_FFFF || cdoff == 0xFFFF_FFFF {
        if e >= 20 && &b[e - 20..e - 16] == b"PK\x06\x07" {
            let o64 = u64_at(b, e - 12).ok_or("localisateur ZIP64 illisible")? as usize;
            if sl(b, o64, 4) != Some(b"PK\x06\x06") {
                return Err("EOCD ZIP64 invalide".into());
            }
            total = u64_at(b, o64 + 32).ok_or("EOCD64 tronqué")?;
            cdsize = u64_at(b, o64 + 40).ok_or("EOCD64 tronqué")?;
            cdoff = u64_at(b, o64 + 48).ok_or("EOCD64 tronqué")?;
        } else {
            return Err("ZIP64 requis mais localisateur absent".into());
        }
    }
    if cdoff.checked_add(cdsize).is_none_or(|x| x > b.len() as u64) {
        return Err("répertoire central hors du fichier (archive tronquée ?)".into());
    }
    if total > b.len() as u64 / 46 {
        return Err("nombre d'entrées incohérent".into());
    }
    let mut pos = cdoff as usize;
    let mut out = Vec::with_capacity(total as usize);
    for i in 0..total {
        if sl(b, pos, 4) != Some(b"PK\x01\x02") {
            return Err(format!("entrée {i} du répertoire central corrompue (signature)"));
        }
        let rd = || format!("entrée {i} du répertoire central tronquée");
        let flags = u16_at(b, pos + 8).ok_or_else(rd)?;
        let method = u16_at(b, pos + 10).ok_or_else(rd)?;
        let crc = u32_at(b, pos + 16).ok_or_else(rd)?;
        let mut csize = u32_at(b, pos + 20).ok_or_else(rd)? as u64;
        let mut usz = u32_at(b, pos + 24).ok_or_else(rd)? as u64;
        let nl = u16_at(b, pos + 28).ok_or_else(rd)? as usize;
        let el = u16_at(b, pos + 30).ok_or_else(rd)? as usize;
        let cl = u16_at(b, pos + 32).ok_or_else(rd)? as usize;
        let mut loff = u32_at(b, pos + 42).ok_or_else(rd)? as u64;
        let name = sl(b, pos + 46, nl).ok_or_else(rd)?;
        let extra = sl(b, pos + 46 + nl, el).ok_or_else(rd)?;
        let (zu, zc, zo) = zip64(extra, usz == 0xFFFF_FFFF, csize == 0xFFFF_FFFF, loff == 0xFFFF_FFFF);
        usz = zu.unwrap_or(usz);
        csize = zc.unwrap_or(csize);
        loff = zo.unwrap_or(loff);
        let mut c = Cand {
            name: String::from_utf8_lossy(name).into_owned(),
            method,
            flags,
            crc,
            csize,
            usize_: usz,
            data_off: 0,
            local_sig_ok: false,
            unusable: None,
        };
        let lo = loff as usize;
        c.local_sig_ok = sl(b, lo, 4) == Some(b"PK\x03\x04");
        match (u16_at(b, lo.wrapping_add(26)), u16_at(b, lo.wrapping_add(28))) {
            (Some(ln), Some(le)) if loff < b.len() as u64 => c.data_off = loff + 30 + ln as u64 + le as u64,
            _ => c.unusable = Some("en-tête local hors du fichier".into()),
        }
        out.push(c);
        pos += 46 + nl + el + cl;
    }
    Ok(out)
}

/// Reconstruit la liste des entrées en parcourant les en-têtes locaux (sans répertoire central).
fn scan_local(b: &[u8], limits: &Limits) -> Vec<Cand> {
    let mut out = Vec::new();
    let mut pos = 0usize;
    loop {
        // (re)synchronisation sur la prochaine signature d'en-tête local
        if sl(b, pos, 4) != Some(b"PK\x03\x04") {
            if matches!(sl(b, pos, 4), Some(s) if s == b"PK\x01\x02" || s == b"PK\x05\x06") {
                break;
            }
            match b.get(pos + 1..).and_then(|r| r.windows(4).position(|w| w == b"PK\x03\x04")) {
                Some(d) => {
                    pos += 1 + d;
                    continue;
                }
                None => break,
            }
        }
        let (Some(flags), Some(method), Some(crc), Some(cs), Some(us), Some(nl), Some(el)) = (
            u16_at(b, pos + 6),
            u16_at(b, pos + 8),
            u32_at(b, pos + 14),
            u32_at(b, pos + 18),
            u32_at(b, pos + 22),
            u16_at(b, pos + 26),
            u16_at(b, pos + 28),
        ) else {
            break;
        };
        let (nl, el) = (nl as usize, el as usize);
        let (Some(name), Some(extra)) = (sl(b, pos + 30, nl), sl(b, pos + 30 + nl, el)) else { break };
        let mut csize = cs as u64;
        let mut usz = us as u64;
        let (zu, zc, _) = zip64(extra, usz == 0xFFFF_FFFF, csize == 0xFFFF_FFFF, false);
        usz = zu.unwrap_or(usz);
        csize = zc.unwrap_or(csize);
        let data_off = pos + 30 + nl + el;
        let mut c = Cand {
            name: String::from_utf8_lossy(name).into_owned(),
            method,
            flags,
            crc,
            csize,
            usize_: usz,
            data_off: data_off as u64,
            local_sig_ok: true,
            unusable: None,
        };
        let mut next = None;
        if flags & 8 != 0 && csize == 0 {
            // tailles dans un descripteur de données : mesurable pour Deflate seulement
            if method == 8 && data_off <= b.len() {
                let mut d = DeflateDecoder::new(&b[data_off..]);
                let ok = io::copy(&mut (&mut d).take(limits.max_total_bytes), &mut io::sink()).is_ok();
                let used = d.total_in() as usize;
                let dd = data_off + used;
                let base = if sl(b, dd, 4) == Some(b"PK\x07\x08") { dd + 4 } else { dd };
                match (ok, u32_at(b, base), u32_at(b, base + 4), u32_at(b, base + 8)) {
                    (true, Some(cr), Some(cs2), Some(us2)) => {
                        c.crc = cr;
                        c.csize = cs2 as u64;
                        c.usize_ = us2 as u64;
                        next = Some(base + 12);
                    }
                    _ => c.unusable = Some("descripteur de données illisible".into()),
                }
            } else {
                c.unusable = Some("tailles inconnues (descripteur de données, méthode non Deflate)".into());
            }
        } else {
            next = data_off.checked_add(csize as usize);
        }
        let stop = c.unusable.is_some() || next.is_none_or(|n| n > b.len());
        out.push(c);
        match next {
            Some(n) if !stop => pos = n,
            _ => {
                if out.last().is_some_and(|c| c.unusable.is_some()) {
                    pos += 4; // continuer la resynchronisation après l'en-tête inutilisable
                    continue;
                }
                break; // tronqué : plus rien après
            }
        }
    }
    out
}

/// Vérifie une entrée. Renvoie (statut, détail, octets vérifiés si INTACT).
fn verify(b: &[u8], c: &Cand, limits: &Limits, keep: bool) -> (Status, String, Option<Vec<u8>>) {
    if let Some(u) = &c.unusable {
        return (Status::Unrecoverable, u.clone(), None);
    }
    if c.flags & 1 != 0 {
        return (Status::RecoveredUnverified, "chiffré : intégrité non vérifiable (Phase 06)".into(), None);
    }
    if c.usize_ > limits.max_total_bytes {
        return (Status::Corrupted, "taille déclarée excessive".into(), None);
    }
    if limits.check_ratio(c.csize, c.usize_).is_err() {
        return (Status::Corrupted, "rapport de compression excessif (bombe ?)".into(), None);
    }
    let start = c.data_off as usize;
    if c.data_off > b.len() as u64 {
        return (Status::Unrecoverable, "données hors du fichier".into(), None);
    }
    let end = start.saturating_add(c.csize as usize);
    if end > b.len() {
        let avail = &b[start..];
        let got = match c.method {
            0 => avail.len() as u64,
            8 => {
                let mut d = DeflateDecoder::new(avail);
                io::copy(&mut (&mut d).take(c.usize_ + 1), &mut io::sink()).unwrap_or(0).max(d.total_out())
            }
            _ => 0,
        };
        return (
            Status::PartiallyRecovered,
            format!("données tronquées : {got} octets décodables sur {} (non écrits)", c.usize_),
            None,
        );
    }
    let raw = &b[start..end];
    let out: Vec<u8> = match c.method {
        0 => raw.to_vec(),
        8 => {
            let mut v = Vec::new();
            if let Err(e) = (&mut DeflateDecoder::new(raw)).take(c.usize_ + 1).read_to_end(&mut v) {
                return (Status::Corrupted, format!("flux Deflate invalide : {e}"), None);
            }
            v
        }
        m => return (Status::Unrecoverable, format!("méthode de compression {m} non gérée"), None),
    };
    if out.len() as u64 != c.usize_ {
        return (Status::Corrupted, format!("taille {} ≠ {} attendue", out.len(), c.usize_), None);
    }
    let got = crc32fast::hash(&out);
    if got != c.crc {
        return (Status::Corrupted, format!("CRC32 incorrect (attendu {:08x}, obtenu {got:08x})", c.crc), None);
    }
    (Status::Intact, "CRC32 et taille confirmés".into(), if keep { Some(out) } else { None })
}

struct Item {
    cand: Cand,
    status: Status,
    detail: String,
    data: Option<Vec<u8>>,
}

struct Analysis {
    size: u64,
    structure_ok: bool,
    issues: Vec<String>,
    items: Vec<Item>,
}

fn analyze(b: &[u8], limits: &Limits, keep: bool) -> Analysis {
    let mut issues = Vec::new();
    let mut structure_ok = true;
    let cands = match parse_cd(b) {
        Ok(v) => v,
        Err(e) => {
            structure_ok = false;
            issues.push(format!("répertoire central inutilisable : {e} — reconstruction par balayage des en-têtes locaux"));
            scan_local(b, limits)
        }
    };
    let mut items = Vec::new();
    for c in cands {
        if !c.local_sig_ok {
            structure_ok = false;
            issues.push(format!("signature d'en-tête local invalide pour {:?}", c.name));
        }
        let (status, detail, data) = verify(b, &c, limits, keep);
        items.push(Item { cand: c, status, detail, data });
    }
    Analysis { size: b.len() as u64, structure_ok, issues, items }
}

fn overall(a: &Analysis) -> (Status, bool) {
    let n = a.items.len();
    if n == 0 {
        return (Status::Unrecoverable, false);
    }
    let cnt = |s| a.items.iter().filter(|i| i.status == s).count();
    let (intact, unv, unr) = (cnt(Status::Intact), cnt(Status::RecoveredUnverified), cnt(Status::Unrecoverable));
    if intact == n {
        return if a.structure_ok { (Status::Intact, false) } else { (Status::Corrupted, true) };
    }
    if intact > 0 {
        return (Status::PartiallyRecovered, false);
    }
    if unv > 0 && unv + unr == n && cnt(Status::Corrupted) == 0 && cnt(Status::PartiallyRecovered) == 0 {
        return (Status::RecoveredUnverified, false);
    }
    if unr == n {
        (Status::Unrecoverable, false)
    } else {
        (Status::Corrupted, false)
    }
}

fn load(path: &Path) -> Result<Vec<u8>> {
    if fs::metadata(path)?.len() > MAX_MEM {
        return Err(Error::LimitExceeded("archive trop grande pour le diagnostic en mémoire (Phase 03)"));
    }
    Ok(fs::read(path)?)
}

fn to_diag(a: &Analysis) -> Diagnosis {
    let (ov, fr) = overall(a);
    Diagnosis {
        size: a.size,
        structure_ok: a.structure_ok,
        issues: a.issues.clone(),
        files: a
            .items
            .iter()
            .map(|i| FileReport { name: i.cand.name.clone(), status: i.status, detail: i.detail.clone() })
            .collect(),
        overall: ov,
        fully_recoverable: fr,
    }
}

/// Noms lus dans le répertoire central par notre propre analyseur (None si illisible
/// ou archive trop grande). Sert à repérer les entrées que la bibliothèque `zip` masque
/// (noms en double : seule la dernière est visible).
pub fn central_names(path: &Path) -> Option<Vec<String>> {
    let b = load(path).ok()?;
    parse_cd(&b).ok().map(|v| v.into_iter().map(|c| c.name).collect())
}

/// Noms apparaissant plusieurs fois dans le répertoire central, avec leur nombre.
pub fn duplicate_names(path: &Path) -> Vec<(String, usize)> {
    let Some(names) = central_names(path) else { return vec![] };
    let mut m = std::collections::BTreeMap::<String, usize>::new();
    for n in names {
        *m.entry(n).or_default() += 1;
    }
    m.into_iter().filter(|(_, c)| *c > 1).collect()
}

/// Diagnostic en lecture seule.
pub fn diagnose(path: &Path, limits: &Limits) -> Result<Diagnosis> {
    let b = load(path)?;
    Ok(to_diag(&analyze(&b, limits, false)))
}

/// Reconstruit une archive saine `dst` avec les seuls fichiers vérifiés (CRC).
/// L'original n'est jamais modifié ; `dst` ne doit pas exister.
pub fn repair(src: &Path, dst: &Path, limits: &Limits) -> Result<RepairReport> {
    if dst.exists() {
        return Err(Error::Archive("la destination existe déjà (jamais écrasée)".into()));
    }
    if let (Ok(a), Ok(b)) = (fs::canonicalize(src), dst.parent().map_or(Ok(Default::default()), fs::canonicalize)) {
        if dst.file_name().is_some_and(|f| b.join(f) == a) {
            return Err(Error::Archive("destination identique à la source".into()));
        }
    }
    let buf = load(src)?;
    let a = analyze(&buf, limits, true);
    let diagnosis = to_diag(&a);
    let opts = SimpleFileOptions::default().compression_method(CompressionMethod::Deflated);
    let mut skipped = Vec::new();
    let mut written = 0usize;
    let mut seen = HashSet::new();
    let file = OpenOptions::new().write(true).create_new(true).open(dst)?;
    let mut zw = ZipWriter::new(file);
    for it in &a.items {
        if let Err(e) = crate::cancel::check() {
            let _ = crate::cancel::suspended(|| zw.finish());
            let _ = fs::remove_file(dst); // sortie partielle : jamais laissée
            return Err(e);
        }
        let Some(data) = &it.data else {
            skipped.push((it.cand.name.clone(), it.detail.clone()));
            continue;
        };
        let is_dir = it.cand.name.ends_with('/');
        let rel = match sanitize_entry_path(it.cand.name.trim_end_matches('/'), limits) {
            Ok(p) => p.to_string_lossy().replace('\\', "/"),
            Err(e) => {
                skipped.push((it.cand.name.clone(), e.to_string()));
                continue;
            }
        };
        if !seen.insert(rel.clone()) {
            skipped.push((it.cand.name.clone(), "nom en double ignoré".into()));
            continue;
        }
        let r = if is_dir {
            zw.add_directory(format!("{rel}/"), opts)
        } else {
            zw.start_file(&rel, opts).and_then(|_| zw.write_all(data).map_err(Into::into))
        };
        match r {
            Ok(()) => written += 1,
            Err(e) => skipped.push((it.cand.name.clone(), format!("écriture : {e}"))),
        }
    }
    let finished = zw.finish();
    if written == 0 || finished.is_err() {
        drop(finished);
        let _ = fs::remove_file(dst);
        return Ok(RepairReport { diagnosis, written: 0, skipped, output_verified: false, overall: Status::Unrecoverable });
    }
    let verified = crate::zip_engine::test(dst, limits, None)
        .map(|t| t.failed.is_empty() && t.ok == written)
        .unwrap_or(false);
    let all = written == a.items.len() && a.items.iter().all(|i| i.status == Status::Intact);
    let overall = if verified && all { Status::Intact } else if verified { Status::PartiallyRecovered } else { Status::RecoveredUnverified };
    Ok(RepairReport { diagnosis, written, skipped, output_verified: verified, overall })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    fn sample(dir: &Path, comp: CompressionMethod) -> PathBuf {
        let p = dir.join("s.zip");
        let mut zw = ZipWriter::new(fs::File::create(&p).unwrap());
        let o = SimpleFileOptions::default().compression_method(comp);
        for i in 0..4u8 {
            zw.start_file(format!("f{i}.bin"), o).unwrap();
            zw.write_all(&vec![i; 3000]).unwrap();
        }
        zw.finish().unwrap();
        p
    }

    fn l() -> Limits {
        Limits::default()
    }

    #[test]
    fn healthy_is_intact() {
        let d = tempfile::tempdir().unwrap();
        let p = sample(d.path(), CompressionMethod::Deflated);
        let g = diagnose(&p, &l()).unwrap();
        assert_eq!(g.overall, Status::Intact);
        assert!(g.structure_ok);
    }

    #[test]
    fn central_directory_removed_is_rebuilt() {
        let d = tempfile::tempdir().unwrap();
        let p = sample(d.path(), CompressionMethod::Deflated);
        let orig = fs::read(&p).unwrap();
        let cd = orig.windows(4).rposition(|w| w == b"PK\x01\x02").unwrap();
        let first_cd = orig.windows(4).position(|w| w == b"PK\x01\x02").unwrap();
        let _ = cd;
        fs::write(&p, &orig[..first_cd]).unwrap();
        let g = diagnose(&p, &l()).unwrap();
        assert!(!g.structure_ok);
        assert!(g.fully_recoverable, "{g:?}");
        let out = d.path().join("fix.zip");
        let r = repair(&p, &out, &l()).unwrap();
        assert_eq!(r.written, 4);
        assert!(r.output_verified);
        assert_eq!(r.overall, Status::Intact);
        assert_eq!(fs::read(&p).unwrap(), &orig[..first_cd], "original modifié !");
    }

    #[test]
    fn corrupt_file_excluded_others_kept() {
        let d = tempfile::tempdir().unwrap();
        let p = sample(d.path(), CompressionMethod::Stored);
        let mut b = fs::read(&p).unwrap();
        let off = b.windows(4).position(|w| w == b"PK\x03\x04").unwrap() + 30 + 6 + 100;
        b[off] ^= 0xFF; // dans f0.bin
        fs::write(&p, &b).unwrap();
        let out = d.path().join("fix.zip");
        let r = repair(&p, &out, &l()).unwrap();
        assert_eq!(r.diagnosis.overall, Status::PartiallyRecovered);
        assert_eq!(r.written, 3);
        assert_eq!(r.skipped.len(), 1);
        assert!(r.output_verified);
    }

    #[test]
    fn truncated_keeps_complete_entries_only() {
        let d = tempfile::tempdir().unwrap();
        let p = sample(d.path(), CompressionMethod::Stored);
        let b = fs::read(&p).unwrap();
        fs::write(&p, &b[..b.len() * 6 / 10]).unwrap();
        let out = d.path().join("fix.zip");
        let r = repair(&p, &out, &l()).unwrap();
        assert!(r.written >= 1 && r.written < 4);
        assert!(r.output_verified);
        assert!(r.diagnosis.files.iter().any(|f| f.status == Status::PartiallyRecovered));
    }

    #[test]
    fn garbage_is_unrecoverable_and_creates_nothing() {
        let d = tempfile::tempdir().unwrap();
        let p = d.path().join("g.zip");
        fs::write(&p, vec![0x5Au8; 4000]).unwrap();
        let out = d.path().join("fix.zip");
        let r = repair(&p, &out, &l()).unwrap();
        assert_eq!(r.overall, Status::Unrecoverable);
        assert!(!out.exists());
    }

    #[test]
    fn never_overwrites_destination() {
        let d = tempfile::tempdir().unwrap();
        let p = sample(d.path(), CompressionMethod::Deflated);
        let out = d.path().join("x.zip");
        fs::write(&out, b"x").unwrap();
        assert!(repair(&p, &out, &l()).is_err());
        assert_eq!(fs::read(&out).unwrap(), b"x");
    }
}
