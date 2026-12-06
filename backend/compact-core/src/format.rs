use serde::Serialize;
use std::io::Read;
use std::path::Path;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub enum Format {
    Zip,
    SevenZ,
    Rar4,
    Rar5,
    Gzip,
    Bzip2,
    Xz,
    Zstd,
    Tar,
}

/// Détecte le format d'après les premiers octets (au moins 512 pour TAR).
pub fn detect_bytes(b: &[u8]) -> Option<Format> {
    if b.starts_with(b"PK\x03\x04") || b.starts_with(b"PK\x05\x06") || b.starts_with(b"PK\x07\x08") {
        Some(Format::Zip)
    } else if b.starts_with(&[0x37, 0x7A, 0xBC, 0xAF, 0x27, 0x1C]) {
        Some(Format::SevenZ)
    } else if b.starts_with(b"Rar!\x1A\x07\x01\x00") {
        Some(Format::Rar5)
    } else if b.starts_with(b"Rar!\x1A\x07\x00") {
        Some(Format::Rar4)
    } else if b.starts_with(&[0x1F, 0x8B]) {
        Some(Format::Gzip)
    } else if b.starts_with(b"BZh") {
        Some(Format::Bzip2)
    } else if b.starts_with(&[0xFD, b'7', b'z', b'X', b'Z', 0x00]) {
        Some(Format::Xz)
    } else if b.starts_with(&[0x28, 0xB5, 0x2F, 0xFD]) {
        Some(Format::Zstd)
    } else if b.len() >= 262 && &b[257..262] == b"ustar" {
        Some(Format::Tar)
    } else {
        None
    }
}

/// Détecte le format d'un fichier sans le modifier (lecture seule).
pub fn detect(path: &Path) -> crate::Result<Format> {
    let mut f = std::fs::File::open(path)?;
    let mut buf = Vec::with_capacity(512);
    f.by_ref().take(512).read_to_end(&mut buf)?;
    detect_bytes(&buf).ok_or(crate::Error::UnknownFormat)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn signatures() {
        assert_eq!(detect_bytes(b"PK\x03\x04xxxx"), Some(Format::Zip));
        assert_eq!(detect_bytes(&[0x37, 0x7A, 0xBC, 0xAF, 0x27, 0x1C, 0, 4]), Some(Format::SevenZ));
        assert_eq!(detect_bytes(b"Rar!\x1A\x07\x00zz"), Some(Format::Rar4));
        assert_eq!(detect_bytes(b"Rar!\x1A\x07\x01\x00zz"), Some(Format::Rar5));
        assert_eq!(detect_bytes(&[0x1F, 0x8B, 8]), Some(Format::Gzip));
        assert_eq!(detect_bytes(b"BZh9"), Some(Format::Bzip2));
        assert_eq!(detect_bytes(&[0xFD, b'7', b'z', b'X', b'Z', 0]), Some(Format::Xz));
        assert_eq!(detect_bytes(&[0x28, 0xB5, 0x2F, 0xFD]), Some(Format::Zstd));
        let mut t = vec![0u8; 512];
        t[257..262].copy_from_slice(b"ustar");
        assert_eq!(detect_bytes(&t), Some(Format::Tar));
        assert_eq!(detect_bytes(b"hello"), None);
        assert_eq!(detect_bytes(b""), None);
    }

    #[test]
    fn detect_file_is_readonly() {
        let d = tempfile::tempdir().unwrap();
        let p = d.path().join("a.zip");
        std::fs::write(&p, b"PK\x03\x04rest").unwrap();
        assert_eq!(detect(&p).unwrap(), Format::Zip);
        assert_eq!(std::fs::read(&p).unwrap(), b"PK\x03\x04rest");
    }
}
