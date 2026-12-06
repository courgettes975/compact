//! Niveau de compression : chaque niveau 0-9 produit une archive valide ; effet mesuré par format.
use compact_core::ops::{self, CreateOpts};
use compact_core::Limits;
use std::fs;
use std::path::Path;

fn text_input(d: &Path) -> std::path::PathBuf {
    let src = d.join("in");
    fs::create_dir_all(&src).unwrap();
    // texte répétitif mais non trivial : très compressible
    let line = "Compact : niveau de compression, ligne numéro ";
    let body: String = (0..6000).map(|i| format!("{line}{}\n", i * 7919 % 10007)).collect();
    fs::write(src.join("a.txt"), &body).unwrap();
    src
}

fn size(p: &Path) -> u64 {
    fs::metadata(p).unwrap().len()
}

#[test]
fn every_level_valid_for_every_compressing_format() {
    let d = tempfile::tempdir().unwrap();
    let src = text_input(d.path());
    for fmt in ["zip", "7z", "tar.gz", "tar.xz"] {
        for lvl in 0..=9u8 {
            let out = d.path().join(format!("o_{fmt}_{lvl}"));
            ops::create_with(&out, std::slice::from_ref(&src), fmt, &CreateOpts { level: Some(lvl), smart: false }, None)
                .unwrap_or_else(|e| panic!("{fmt} niveau {lvl}: {e}"));
            let r = ops::test(&out, &Limits::default(), None).unwrap();
            assert_eq!(r["ok"], true, "{fmt} niveau {lvl} : test d'intégrité");
        }
    }
}

#[test]
fn level_zero_stores_for_zip_and_gzip_and_nine_is_smaller() {
    let d = tempfile::tempdir().unwrap();
    let src = text_input(d.path());
    let raw = size(&src.join("a.txt"));
    for fmt in ["zip", "tar.gz"] {
        let mk = |l: u8| {
            let out = d.path().join(format!("s_{fmt}_{l}"));
            ops::create_with(&out, std::slice::from_ref(&src), fmt, &CreateOpts { level: Some(l), smart: false }, None).unwrap();
            size(&out)
        };
        let (s0, s1, s9) = (mk(0), mk(1), mk(9));
        assert!(s0 >= raw, "{fmt} niveau 0 doit stocker (>= taille brute): {s0} < {raw}");
        assert!(s1 < raw / 2, "{fmt} niveau 1 doit compresser");
        assert!(s9 <= s1, "{fmt} niveau 9 ne doit pas être plus gros que le niveau 1");
    }
}

#[test]
fn level_above_nine_is_rejected() {
    let d = tempfile::tempdir().unwrap();
    let src = text_input(d.path());
    let r = ops::create_with(&d.path().join("x.zip"), &[src], "zip", &CreateOpts { level: Some(10), smart: false }, None);
    assert!(r.is_err());
}
