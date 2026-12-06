//! Création d'images ISO 9660 + Joliet (noms longs et Unicode). Création SEULEMENT : pas de lecture ni
//! d'extraction ISO dans ce moteur. Pas de Rock Ridge (droits/liens Unix), pas d'El Torito (non amorçable),
//! pas de fichier >= 4 Gio (extent unique 32 bits), pas de chiffrement. Liens symboliques ignorés.
use crate::{Error, Result};
use std::fs::{self, File, OpenOptions};
use std::io::{Read, Write};
use std::path::{Path, PathBuf};

const SECTOR: u64 = 2048;
const MAX_FILE: u64 = 0xFFFF_FFFF - 2047; // reste adressable en un seul extent
const MAX_J_UNITS: usize = 64; // limite de longueur Joliet (unités UTF-16)

struct Node {
    name: String,
    iso: String,        // nom ISO 9660 (niveau 1, majuscules, ;1 pour les fichiers)
    joliet: Vec<u8>,    // nom UTF-16BE
    is_dir: bool,
    src: PathBuf,
    size: u64,
    children: Vec<usize>,
    parent: usize,
    ext_p: u32,
    ext_j: u32,
    len_p: u32,
    len_j: u32,
}

fn err(m: impl Into<String>) -> Error {
    Error::Archive(m.into())
}

fn both32(v: u32) -> [u8; 8] {
    let mut b = [0u8; 8];
    b[..4].copy_from_slice(&v.to_le_bytes());
    b[4..].copy_from_slice(&v.to_be_bytes());
    b
}

fn both16(v: u16) -> [u8; 4] {
    let mut b = [0u8; 4];
    b[..2].copy_from_slice(&v.to_le_bytes());
    b[2..].copy_from_slice(&v.to_be_bytes());
    b
}

/// (année, mois, jour, h, m, s) UTC depuis un horodatage Unix.
fn civil(t: u64) -> (u32, u32, u32, u32, u32, u32) {
    let days = (t / 86400) as i64;
    let s = (t % 86400) as u32;
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146_096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = (doy - (153 * mp + 2) / 5 + 1) as u32;
    let m = if mp < 10 { mp + 3 } else { mp - 9 } as u32;
    let y = (if m <= 2 { y + 1 } else { y }) as u32;
    (y, m, d, s / 3600, (s % 3600) / 60, s % 60)
}

fn rec_date(t: u64) -> [u8; 7] {
    let (y, m, d, h, mi, s) = civil(t);
    [(y.saturating_sub(1900)).min(255) as u8, m as u8, d as u8, h as u8, mi as u8, s as u8, 0]
}

fn vol_date(t: u64) -> Vec<u8> {
    let (y, m, d, h, mi, s) = civil(t);
    let mut v = format!("{y:04}{m:02}{d:02}{h:02}{mi:02}{s:02}00").into_bytes();
    v.push(0);
    v
}

fn iso_clean(s: &str, max: usize) -> String {
    let mut o: String = s
        .chars()
        .map(|c| {
            let u = c.to_ascii_uppercase();
            if u.is_ascii_uppercase() || u.is_ascii_digit() || u == '_' { u } else { '_' }
        })
        .collect();
    o.truncate(max);
    if o.is_empty() {
        o.push('_');
    }
    o
}

fn iso_name(name: &str, is_dir: bool, taken: &mut Vec<String>) -> String {
    let (stem, ext) = if is_dir {
        (name.to_string(), String::new())
    } else {
        match name.rfind('.') {
            Some(i) if i > 0 => (name[..i].to_string(), name[i + 1..].to_string()),
            _ => (name.to_string(), String::new()),
        }
    };
    let ext = iso_clean(&ext, 3);
    let ext = if is_dir || name.rfind('.').is_none_or(|i| i == 0) { String::new() } else { ext };
    let mut n = 0u32;
    loop {
        let suffix = if n == 0 { String::new() } else { n.to_string() };
        let base = iso_clean(&stem, 8usize.saturating_sub(suffix.len()).max(1));
        let cand = if is_dir {
            format!("{base}{suffix}")
        } else if ext.is_empty() {
            format!("{base}{suffix}.;1")
        } else {
            format!("{base}{suffix}.{ext};1")
        };
        if !taken.contains(&cand) {
            taken.push(cand.clone());
            return cand;
        }
        n += 1;
    }
}

fn joliet_name(name: &str, taken: &mut Vec<Vec<u8>>) -> Vec<u8> {
    let clean: String = name.chars().map(|c| if "*/:;?\\".contains(c) || (c as u32) < 32 { '_' } else { c }).collect();
    let mut units: Vec<u16> = clean.encode_utf16().collect();
    let mut n = 0u32;
    loop {
        let mut u = units.clone();
        if n > 0 {
            let suf: Vec<u16> = format!("~{n}").encode_utf16().collect();
            // insère avant l'extension quand il y en a une
            let dot = u.iter().rposition(|&c| c == b'.' as u16).filter(|&i| i > 0).unwrap_or(u.len());
            let tail = u.split_off(dot);
            u.extend(suf);
            u.extend(tail);
        }
        if u.len() > MAX_J_UNITS {
            let dot = u.iter().rposition(|&c| c == b'.' as u16).filter(|&i| i > 0);
            let ext: Vec<u16> = dot.map(|i| u[i..].to_vec()).unwrap_or_default();
            let keep = MAX_J_UNITS.saturating_sub(ext.len());
            let mut s: Vec<u16> = u[..keep.min(dot.unwrap_or(u.len()))].to_vec();
            s.extend(ext);
            u = s;
        }
        let bytes: Vec<u8> = u.iter().flat_map(|c| c.to_be_bytes()).collect();
        if !taken.contains(&bytes) {
            taken.push(bytes.clone());
            return bytes;
        }
        n += 1;
        units = clean.encode_utf16().collect();
    }
}

fn scan(arena: &mut Vec<Node>, parent: usize, path: &Path, name: &str, n: &mut u64) -> Result<usize> {
    crate::cancel::check()?;
    let md = fs::symlink_metadata(path)?;
    if md.file_type().is_symlink() {
        return Err(err("lien symbolique ignoré"));
    }
    let is_dir = md.is_dir();
    if !is_dir && md.len() >= MAX_FILE {
        return Err(err(format!("fichier trop gros pour ISO 9660 (>= 4 Gio) : {}", path.display())));
    }
    let id = arena.len();
    arena.push(Node {
        name: name.to_string(),
        iso: String::new(),
        joliet: Vec::new(),
        is_dir,
        src: path.to_path_buf(),
        size: if is_dir { 0 } else { md.len() },
        children: Vec::new(),
        parent,
        ext_p: 0,
        ext_j: 0,
        len_p: 0,
        len_j: 0,
    });
    if is_dir {
        let mut kids: Vec<_> = fs::read_dir(path)?.collect::<std::io::Result<Vec<_>>>()?;
        kids.sort_by_key(|e| e.file_name());
        for k in kids {
            let kn = k.file_name().to_string_lossy().into_owned();
            match scan(arena, id, &k.path(), &kn, n) {
                Ok(c) => arena[id].children.push(c),
                Err(Error::Archive(m)) if m == "lien symbolique ignoré" => {}
                Err(e) => return Err(e),
            }
        }
    } else {
        *n += 1;
    }
    Ok(id)
}

fn assign_names(arena: &mut [Node], dir: usize) {
    let kids = arena[dir].children.clone();
    let mut tp = Vec::new();
    let mut tj = Vec::new();
    for &k in &kids {
        let (nm, d) = (arena[k].name.clone(), arena[k].is_dir);
        arena[k].iso = iso_name(&nm, d, &mut tp);
        arena[k].joliet = joliet_name(&nm, &mut tj);
    }
    for k in kids {
        if arena[k].is_dir {
            assign_names(arena, k);
        }
    }
}

fn ident(a: &[Node], i: usize, j: bool) -> Vec<u8> {
    if j { a[i].joliet.clone() } else { a[i].iso.as_bytes().to_vec() }
}

fn sorted_children(a: &[Node], d: usize, j: bool) -> Vec<usize> {
    let mut k = a[d].children.clone();
    k.sort_by_key(|&i| ident(a, i, j));
    k
}

fn rec_len(idlen: usize) -> usize {
    let l = 33 + idlen;
    l + (l % 2)
}

fn dir_size(a: &[Node], d: usize, j: bool) -> u32 {
    let mut pos: u64 = 0;
    let mut add = |l: usize| {
        if pos % SECTOR + l as u64 > SECTOR {
            pos = pos.div_ceil(SECTOR) * SECTOR;
        }
        pos += l as u64;
    };
    add(rec_len(1));
    add(rec_len(1));
    for k in sorted_children(a, d, j) {
        add(rec_len(ident(a, k, j).len()));
    }
    (pos.div_ceil(SECTOR).max(1) * SECTOR) as u32
}

fn record(out: &mut Vec<u8>, id: &[u8], extent: u32, len: u32, dir: bool, t: u64) {
    let rl = rec_len(id.len());
    let start = out.len();
    out.push(rl as u8);
    out.push(0);
    out.extend(both32(extent));
    out.extend(both32(len));
    out.extend(rec_date(t));
    out.push(if dir { 2 } else { 0 });
    out.push(0);
    out.push(0);
    out.extend(both16(1));
    out.push(id.len() as u8);
    out.extend(id);
    while out.len() - start < rl {
        out.push(0);
    }
}

fn dir_bytes(a: &[Node], d: usize, j: bool, t: u64) -> Vec<u8> {
    let ext = |i: usize| if j { a[i].ext_j } else { a[i].ext_p };
    let ln = |i: usize| if j { a[i].len_j } else { a[i].len_p };
    let mut out: Vec<u8> = Vec::new();
    let put = |out: &mut Vec<u8>, rl: usize, f: &dyn Fn(&mut Vec<u8>)| {
        if (out.len() as u64) % SECTOR + rl as u64 > SECTOR {
            let pad = (SECTOR - (out.len() as u64) % SECTOR) as usize;
            out.extend(std::iter::repeat_n(0u8, pad));
        }
        f(out);
    };
    let par = a[d].parent;
    put(&mut out, rec_len(1), &|o| record(o, &[0], ext(d), ln(d), true, t));
    put(&mut out, rec_len(1), &|o| record(o, &[1], ext(par), ln(par), true, t));
    for k in sorted_children(a, d, j) {
        let id = ident(a, k, j);
        put(&mut out, rec_len(id.len()), &|o| record(o, &id, ext(k), if a[k].is_dir { ln(k) } else { a[k].size as u32 }, a[k].is_dir, t));
    }
    out.resize(ln(d) as usize, 0);
    out
}

/// Répertoires dans l'ordre exigé par la table des chemins (largeur d'abord, trié).
fn bfs_dirs(a: &[Node], j: bool) -> Vec<usize> {
    let mut order = vec![0usize];
    let mut i = 0;
    while i < order.len() {
        let d = order[i];
        for k in sorted_children(a, d, j) {
            if a[k].is_dir {
                order.push(k);
            }
        }
        i += 1;
    }
    order
}

fn path_table(a: &[Node], j: bool, big: bool) -> Vec<u8> {
    let order = bfs_dirs(a, j);
    let num = |d: usize| order.iter().position(|&x| x == d).unwrap() as u16 + 1;
    let mut out = Vec::new();
    for &d in &order {
        let id = if d == 0 { vec![0u8] } else { ident(a, d, j) };
        out.push(id.len() as u8);
        out.push(0);
        let e = if j { a[d].ext_j } else { a[d].ext_p };
        let p = if d == 0 { 1 } else { num(a[d].parent) };
        if big {
            out.extend(e.to_be_bytes());
            out.extend(p.to_be_bytes());
        } else {
            out.extend(e.to_le_bytes());
            out.extend(p.to_le_bytes());
        }
        out.extend(&id);
        if id.len() % 2 == 1 {
            out.push(0);
        }
    }
    out
}

fn put_str(buf: &mut [u8], off: usize, len: usize, s: &str, joliet: bool) {
    if joliet {
        let mut u: Vec<u8> = s.encode_utf16().take(len / 2).flat_map(|c| c.to_be_bytes()).collect();
        while u.len() < len {
            u.extend([0, 0x20]);
        }
        buf[off..off + len].copy_from_slice(&u[..len]);
    } else {
        let mut b = s.as_bytes().to_vec();
        b.resize(len, b' ');
        buf[off..off + len].copy_from_slice(&b[..len]);
    }
}

#[allow(clippy::too_many_arguments)]
fn volume_descriptor(a: &[Node], j: bool, label: &str, total: u32, pt_len: u32, lp: u32, mp: u32, t: u64) -> Vec<u8> {
    let mut b = vec![0u8; SECTOR as usize];
    b[0] = if j { 2 } else { 1 };
    b[1..6].copy_from_slice(b"CD001");
    b[6] = 1;
    put_str(&mut b, 8, 32, "", j);
    put_str(&mut b, 40, 32, label, j);
    b[80..88].copy_from_slice(&both32(total));
    if j {
        b[88..91].copy_from_slice(b"%/E");
    }
    b[120..124].copy_from_slice(&both16(1));
    b[124..128].copy_from_slice(&both16(1));
    b[128..132].copy_from_slice(&both16(SECTOR as u16));
    b[132..140].copy_from_slice(&both32(pt_len));
    b[140..144].copy_from_slice(&lp.to_le_bytes());
    b[148..152].copy_from_slice(&mp.to_be_bytes());
    let mut root = Vec::new();
    let (e, l) = if j { (a[0].ext_j, a[0].len_j) } else { (a[0].ext_p, a[0].len_p) };
    record(&mut root, &[0], e, l, true, t);
    b[156..190].copy_from_slice(&root);
    for off in [190usize, 318, 446, 574] {
        put_str(&mut b, off, 128, "", j);
    }
    put_str(&mut b, 574, 128, "Compact", j);
    for off in [702usize, 739, 776] {
        put_str(&mut b, off, 37, "", j);
    }
    let d = vol_date(t);
    b[813..830].copy_from_slice(&d);
    b[830..847].copy_from_slice(&d);
    let zero = {
        let mut z = b"0000000000000000".to_vec();
        z.push(0);
        z
    };
    b[847..864].copy_from_slice(&zero);
    b[864..881].copy_from_slice(&d);
    b[881] = 1;
    b
}

/// Crée une image ISO 9660 + Joliet. `out` ne doit pas exister. Retourne le nombre de fichiers.
pub fn create(out: &Path, inputs: &[PathBuf]) -> Result<u64> {
    if inputs.is_empty() {
        return Err(err("aucune entrée"));
    }
    // Arbre : racine fictive (0) portant les entrées données.
    let mut a: Vec<Node> = vec![Node {
        name: String::new(),
        iso: String::new(),
        joliet: Vec::new(),
        is_dir: true,
        src: PathBuf::new(),
        size: 0,
        children: Vec::new(),
        parent: 0,
        ext_p: 0,
        ext_j: 0,
        len_p: 0,
        len_j: 0,
    }];
    let mut n = 0u64;
    for p in inputs {
        let name = p.file_name().ok_or_else(|| err("entrée sans nom"))?.to_string_lossy().into_owned();
        match scan(&mut a, 0, p, &name, &mut n) {
            Ok(c) => a[0].children.push(c),
            Err(Error::Archive(m)) if m == "lien symbolique ignoré" => {}
            Err(e) => return Err(e),
        }
    }
    assign_names(&mut a, 0);
    let f = OpenOptions::new().write(true).create_new(true).open(out)?;
    let r = write_image(f, &mut a);
    if r.is_err() {
        let _ = fs::remove_file(out);
    }
    r.map(|_| n).map_err(crate::cancel::map_io)
}

fn write_image(f: File, a: &mut [Node]) -> Result<()> {
    let t = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0);
    let mut w = crate::cancel::CancelWriter(f);
    // Tailles des répertoires et des tables de chemins.
    let dirs: Vec<usize> = (0..a.len()).filter(|&i| a[i].is_dir).collect();
    for &d in &dirs {
        a[d].len_p = dir_size(a, d, false);
        a[d].len_j = dir_size(a, d, true);
    }
    let sec = |bytes: usize| (bytes as u64).div_ceil(SECTOR) as u32;
    let pt_len = path_table(a, false, false).len();
    let jpt_len = path_table(a, true, false).len();
    let mut next: u32 = 19;
    let (lp, mp) = (next, next + sec(pt_len));
    next = mp + sec(pt_len);
    let (jlp, jmp) = (next, next + sec(jpt_len));
    next = jmp + sec(jpt_len);
    // Extents des répertoires (primaire puis Joliet) puis des fichiers.
    for d in bfs_dirs(a, false) {
        a[d].ext_p = next;
        next += a[d].len_p / SECTOR as u32;
    }
    for d in bfs_dirs(a, true) {
        a[d].ext_j = next;
        next += a[d].len_j / SECTOR as u32;
    }
    let files: Vec<usize> = (0..a.len()).filter(|&i| !a[i].is_dir).collect();
    for &fi in &files {
        a[fi].ext_p = next;
        a[fi].ext_j = next;
        next += (a[fi].size.div_ceil(SECTOR)) as u32;
    }
    let total = next;
    // Écriture : zone système, descripteurs, tables, répertoires, données.
    w.write_all(&vec![0u8; 16 * SECTOR as usize])?;
    w.write_all(&volume_descriptor(a, false, "COMPACT", total, pt_len as u32, lp, mp, t))?;
    w.write_all(&volume_descriptor(a, true, "COMPACT", total, jpt_len as u32, jlp, jmp, t))?;
    let mut term = vec![0u8; SECTOR as usize];
    term[0] = 255;
    term[1..6].copy_from_slice(b"CD001");
    term[6] = 1;
    w.write_all(&term)?;
    let pad = |v: Vec<u8>| {
        let mut v = v;
        v.resize(sec(v.len()) as usize * SECTOR as usize, 0);
        v
    };
    w.write_all(&pad(path_table(a, false, false)))?;
    w.write_all(&pad(path_table(a, false, true)))?;
    w.write_all(&pad(path_table(a, true, false)))?;
    w.write_all(&pad(path_table(a, true, true)))?;
    for d in bfs_dirs(a, false) {
        w.write_all(&dir_bytes(a, d, false, t))?;
    }
    for d in bfs_dirs(a, true) {
        w.write_all(&dir_bytes(a, d, true, t))?;
    }
    let mut buf = vec![0u8; 1 << 16];
    for &fi in &files {
        crate::cancel::check()?;
        let mut src = File::open(&a[fi].src)?;
        let mut left = a[fi].size;
        while left > 0 {
            let want = left.min(buf.len() as u64) as usize;
            let got = src.read(&mut buf[..want])?;
            if got == 0 {
                return Err(err(format!("fichier modifié pendant la lecture : {}", a[fi].src.display())));
            }
            w.write_all(&buf[..got])?;
            left -= got as u64;
        }
        let padn = (SECTOR - a[fi].size % SECTOR) % SECTOR;
        w.write_all(&vec![0u8; padn as usize])?;
    }
    w.flush()?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_are_unique_and_valid() {
        let mut t = Vec::new();
        assert_eq!(iso_name("Lisez moi.txt", false, &mut t), "LISEZ_MO.TXT;1");
        assert_eq!(iso_name("lisez_moi.txt", false, &mut t), "LISEZ_M1.TXT;1");
        assert_eq!(iso_name("Dossier.v2", true, &mut t), "DOSSIER_");
        let mut tj = Vec::new();
        let a = joliet_name("a:b?.txt", &mut tj);
        assert_eq!(a, "a_b_.txt".encode_utf16().flat_map(|c| c.to_be_bytes()).collect::<Vec<u8>>());
    }

    #[test]
    fn civil_epoch() {
        assert_eq!(civil(0), (1970, 1, 1, 0, 0, 0));
        assert_eq!(civil(1_800_000_000), (2027, 1, 15, 8, 0, 0));
    }

    #[test]
    fn writes_valid_skeleton() {
        let d = tempfile::tempdir().unwrap();
        let s = d.path().join("src");
        fs::create_dir_all(s.join("sub")).unwrap();
        fs::write(s.join("a.txt"), b"bonjour").unwrap();
        fs::write(s.join("sub/b.bin"), vec![7u8; 5000]).unwrap();
        fs::write(s.join("vide"), b"").unwrap();
        let out = d.path().join("x.iso");
        assert_eq!(create(&out, &[s]).unwrap(), 3);
        let b = fs::read(&out).unwrap();
        assert_eq!(b.len() % 2048, 0);
        assert_eq!(&b[16 * 2048 + 1..16 * 2048 + 6], b"CD001");
        assert_eq!(b[16 * 2048], 1);
        assert_eq!(b[17 * 2048], 2);
        assert_eq!(b[18 * 2048], 255);
        // taille déclarée = taille réelle
        let total = u32::from_le_bytes(b[16 * 2048 + 80..16 * 2048 + 84].try_into().unwrap()) as usize;
        assert_eq!(total * 2048, b.len());
        // le contenu est présent tel quel
        assert!(b.windows(7).any(|w| w == b"bonjour"));
        // refuse d'écraser
        assert!(create(&out, &[d.path().join("src")]).is_err());
    }
}
