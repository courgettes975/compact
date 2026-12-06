use crate::{Error, Limits, Result};
use std::path::{Component, Path, PathBuf};

fn bad(path: &str, reason: &'static str) -> Error {
    Error::UnsafePath { path: path.to_string(), reason }
}

/// Valide et normalise un nom d'entrée d'archive en chemin relatif sûr.
/// Rejette : vide, NUL, absolu (`/x`, `\x`, `C:`), UNC, composant `..`,
/// profondeur excessive. Les `\` sont traités comme séparateurs.
pub fn sanitize_entry_path(name: &str, limits: &Limits) -> Result<PathBuf> {
    if name.is_empty() {
        return Err(bad(name, "nom vide"));
    }
    if name.contains('\0') {
        return Err(bad(name, "octet NUL"));
    }
    let norm = name.replace('\\', "/");
    if norm.starts_with('/') {
        return Err(bad(name, "chemin absolu"));
    }
    let b = norm.as_bytes();
    if b.len() >= 2 && b[1] == b':' && b[0].is_ascii_alphabetic() {
        return Err(bad(name, "lettre de lecteur"));
    }
    let mut out = PathBuf::new();
    let mut depth = 0usize;
    for part in norm.split('/') {
        match part {
            "" | "." => continue,
            ".." => return Err(bad(name, "traversée de répertoires")),
            p if p.contains(':') => return Err(bad(name, "caractère ':' interdit")),
            p => {
                out.push(p);
                depth += 1;
            }
        }
    }
    if depth == 0 {
        return Err(bad(name, "nom vide"));
    }
    if depth > limits.max_depth {
        return Err(bad(name, "profondeur excessive"));
    }
    // Garde-fou final : aucun composant non normal.
    if out.components().any(|c| !matches!(c, Component::Normal(_))) {
        return Err(bad(name, "composant invalide"));
    }
    Ok(out)
}

/// Joint un nom d'entrée à la racine d'extraction, avec validation.
pub fn safe_join(root: &Path, name: &str, limits: &Limits) -> Result<PathBuf> {
    Ok(root.join(sanitize_entry_path(name, limits)?))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn l() -> Limits {
        Limits::default()
    }

    #[test]
    fn accepts_normal() {
        assert_eq!(sanitize_entry_path("a/b/c.txt", &l()).unwrap(), PathBuf::from("a/b/c.txt"));
        assert_eq!(sanitize_entry_path("a\\b.txt", &l()).unwrap(), PathBuf::from("a/b.txt"));
        assert_eq!(sanitize_entry_path("./a//b", &l()).unwrap(), PathBuf::from("a/b"));
        assert!(sanitize_entry_path("été/日本語.bin", &l()).is_ok());
    }

    #[test]
    fn rejects_hostile() {
        for n in [
            "../evil", "a/../../evil", "..\\evil", "/etc/passwd", "\\\\srv\\share\\x",
            "C:/evil.txt", "C:\\evil", "", ".", "a\0b", "a/b:stream",
        ] {
            assert!(sanitize_entry_path(n, &l()).is_err(), "devrait rejeter {n:?}");
        }
    }

    #[test]
    fn rejects_depth() {
        let deep = "a/".repeat(200) + "f";
        assert!(sanitize_entry_path(&deep, &l()).is_err());
    }

    #[test]
    fn join_stays_inside_root() {
        let root = Path::new("out");
        let p = safe_join(root, "x/y.txt", &l()).unwrap();
        assert!(p.starts_with(root));
        assert!(safe_join(root, "../x", &l()).is_err());
    }

    #[test]
    fn limits_checks() {
        let lim = Limits::default();
        assert!(lim.check_ratio(10, 10_000_000).is_err());
        assert!(lim.check_ratio(1000, 5000).is_ok());
        assert!(lim.check_files(lim.max_files + 1).is_err());
        assert!(lim.check_total(lim.max_total_bytes + 1).is_err());
    }
}
