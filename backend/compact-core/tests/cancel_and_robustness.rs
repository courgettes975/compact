//! Phase 11 : annulation, interruption, fichiers partiels/temporaires, concurrence (SEC-009/010/012/013/014).
use compact_core::cancel::{scope, CancelToken};
use compact_core::{ops, Error, Limits};
use std::fs;
use std::path::{Path, PathBuf};

fn big_input(d: &Path) -> PathBuf {
    let src = d.join("in");
    fs::create_dir_all(&src).unwrap();
    // 3 fichiers pseudo-aléatoires (peu compressibles) : plusieurs blocs de 64 Kio chacun
    for k in 0..3u8 {
        let mut x = 0x9E37_79B9u32 ^ u32::from(k);
        let data: Vec<u8> = (0..600_000)
            .map(|_| {
                x ^= x << 13;
                x ^= x >> 17;
                x ^= x << 5;
                (x >> 3) as u8
            })
            .collect();
        fs::write(src.join(format!("f{k}.bin")), data).unwrap();
    }
    src
}

fn files_under(p: &Path) -> Vec<PathBuf> {
    let mut v = vec![];
    if let Ok(rd) = fs::read_dir(p) {
        for e in rd.flatten() {
            let q = e.path();
            if q.is_dir() { v.extend(files_under(&q)) } else { v.push(q) }
        }
    }
    v
}

const FORMATS: [&str; 5] = ["zip", "7z", "tar", "tar.gz", "tar.xz"];

#[test]
fn cancel_during_create_leaves_no_partial_archive_for_every_format() {
    let d = tempfile::tempdir().unwrap();
    let src = big_input(d.path());
    for fmt in FORMATS {
        for n in [0, 3, 12] {
            let out = d.path().join(format!("o-{n}.{fmt}"));
            let t = CancelToken::cancel_after_checks(n);
            let r = scope(&t, || ops::create(&out, std::slice::from_ref(&src), fmt, None));
            assert!(matches!(r, Err(Error::Cancelled)), "{fmt} n={n}: {r:?}");
            assert!(!out.exists(), "{fmt} n={n}: archive partielle laissée");
        }
    }
}

#[test]
fn cancel_does_not_remove_a_preexisting_output() {
    let d = tempfile::tempdir().unwrap();
    let src = big_input(d.path());
    let out = d.path().join("deja.zip");
    fs::write(&out, b"important").unwrap();
    let t = CancelToken::new();
    let r = scope(&t, || ops::create(&out, &[src], "zip", None));
    assert!(r.is_err());
    assert_eq!(fs::read(&out).unwrap(), b"important", "create_new : l'existant n'est ni écrasé ni supprimé");
}

#[test]
fn cancel_during_extract_leaves_no_partial_file_for_every_format() {
    let d = tempfile::tempdir().unwrap();
    let src = big_input(d.path());
    for fmt in FORMATS {
        let arc = d.path().join(format!("a.{fmt}"));
        ops::create(&arc, std::slice::from_ref(&src), fmt, None).unwrap();
        for n in [1, 6, 14] {
            let dest = d.path().join(format!("x-{fmt}-{n}"));
            let t = CancelToken::cancel_after_checks(n);
            let r = scope(&t, || ops::extract(&arc, &dest, &Limits::default(), None));
            assert!(r.is_err(), "{fmt} n={n}: devrait être annulé : {r:?}");
            // chaque fichier présent doit être COMPLET (jamais un fichier tronqué)
            for f in files_under(&dest) {
                let orig = src.join(f.file_name().unwrap());
                assert_eq!(fs::read(&f).unwrap(), fs::read(orig).unwrap(), "{fmt} n={n}: fichier partiel {f:?}");
            }
        }
    }
}

#[test]
fn cancel_never_modifies_the_original_archive() {
    let d = tempfile::tempdir().unwrap();
    let src = big_input(d.path());
    let arc = d.path().join("a.zip");
    ops::create(&arc, &[src], "zip", None).unwrap();
    let before = fs::read(&arc).unwrap();
    let t = CancelToken::cancel_after_checks(4);
    let _ = scope(&t, || ops::extract(&arc, &d.path().join("x"), &Limits::default(), None));
    let t = CancelToken::cancel_after_checks(2);
    let r = scope(&t, || ops::modify(&arc, &d.path().join("m.zip"), &[], &["in/f0.bin".into()], &Limits::default(), None));
    assert!(r.is_err());
    assert!(!d.path().join("m.zip").exists(), "sortie partielle de modify supprimée");
    assert_eq!(fs::read(&arc).unwrap(), before);
}

#[test]
fn cancel_in_bench_and_split_and_repair_cleans_up() {
    let d = tempfile::tempdir().unwrap();
    let src = big_input(d.path());
    let t = CancelToken::cancel_after_checks(5);
    assert!(matches!(scope(&t, || ops::bench(std::slice::from_ref(&src), 1)), Err(Error::Cancelled)));

    let arc = d.path().join("a.zip");
    ops::create(&arc, &[src], "zip", None).unwrap();
    let t = CancelToken::cancel_after_checks(3);
    let r = scope(&t, || ops::split(&arc, 700_000));
    assert!(r.is_err());
    let parts: Vec<_> = fs::read_dir(d.path()).unwrap().flatten().filter(|e| e.file_name().to_string_lossy().contains(".zip.0")).collect();
    assert!(parts.is_empty(), "volumes partiels supprimés : {parts:?}");

    let t = CancelToken::cancel_after_checks(0);
    let rep = d.path().join("rep.zip");
    let r = scope(&t, || ops::repair(&arc, &rep, &Limits::default(), None));
    assert!(r.is_err());
    assert!(!rep.exists());
}

#[test]
fn token_is_per_thread_one_cancel_does_not_stop_the_other() {
    let d = tempfile::tempdir().unwrap();
    let src = big_input(d.path());
    let arc = d.path().join("a.zip");
    ops::create(&arc, std::slice::from_ref(&src), "zip", None).unwrap();
    let (a2, d2) = (arc.clone(), d.path().to_path_buf());
    let cancelled = std::thread::spawn(move || {
        let t = CancelToken::new();
        t.cancel();
        scope(&t, || ops::extract(&a2, &d2.join("c"), &Limits::default(), None))
    });
    let (a3, d3) = (arc, d.path().to_path_buf());
    let ok = std::thread::spawn(move || ops::extract(&a3, &d3.join("ok"), &Limits::default(), None));
    assert!(matches!(cancelled.join().unwrap(), Err(Error::Cancelled)));
    assert!(ok.join().unwrap().is_ok());
    assert_eq!(files_under(&d.path().join("ok")).len(), 3);
}

#[test]
fn concurrent_extractions_into_same_dest_never_overwrite_or_corrupt() {
    let d = tempfile::tempdir().unwrap();
    let src = big_input(d.path());
    for fmt in ["zip", "7z", "tar.gz"] {
        let arc = d.path().join(format!("c.{fmt}"));
        ops::create(&arc, std::slice::from_ref(&src), fmt, None).unwrap();
        let dest = d.path().join(format!("shared-{fmt}"));
        let hs: Vec<_> = (0..4)
            .map(|_| {
                let (a, de) = (arc.clone(), dest.clone());
                std::thread::spawn(move || ops::extract(&a, &de, &Limits::default(), None))
            })
            .collect();
        for h in hs {
            let _ = h.join().unwrap(); // chacun peut refuser des fichiers déjà créés par un autre : acceptable
        }
        let got = files_under(&dest);
        assert_eq!(got.len(), 3, "{fmt}: {got:?}");
        for f in got {
            assert_eq!(fs::read(&f).unwrap(), fs::read(src.join(f.file_name().unwrap())).unwrap(), "{fmt}: contenu corrompu");
        }
    }
}

#[test]
fn concurrent_create_to_same_output_exactly_one_wins_and_result_is_valid() {
    let d = tempfile::tempdir().unwrap();
    let src = big_input(d.path());
    let out = d.path().join("race.zip");
    let hs: Vec<_> = (0..4)
        .map(|_| {
            let (o, s) = (out.clone(), src.clone());
            std::thread::spawn(move || ops::create(&o, &[s], "zip", None).is_ok())
        })
        .collect();
    let wins = hs.into_iter().filter(|_| true).map(|h| h.join().unwrap()).filter(|&b| b).count();
    assert_eq!(wins, 1, "create_new : un seul gagnant");
    assert_eq!(ops::test(&out, &Limits::default(), None).unwrap()["ok"], true);
}

/// Régression (fuzz Phase 11) : un TAR.GZ / TAR.XZ aux DONNÉES altérées ne doit jamais passer `test`
/// avec un contenu différent (la somme de contrôle de fin de flux doit être lue).
#[test]
fn corrupted_tar_gz_and_xz_are_never_reported_intact_with_wrong_data() {
    let d = tempfile::tempdir().unwrap();
    let src = d.path().join("in");
    fs::create_dir_all(&src).unwrap();
    let text: String = (0..400).map(|i| format!("ligne compressible {i}
")).collect();
    fs::write(src.join("t.txt"), &text).unwrap();
    for fmt in ["tar.gz", "tar.xz"] {
        let arc = d.path().join(format!("a.{fmt}"));
        ops::create(&arc, std::slice::from_ref(&src), fmt, None).unwrap();
        let data = fs::read(&arc).unwrap();
        let mut undetected_wrong = 0;
        for pos in (12..data.len().saturating_sub(12)).step_by(3) {
            let mut b = data.clone();
            b[pos] ^= 0x55;
            let m = d.path().join(format!("m.{fmt}"));
            fs::write(&m, &b).unwrap();
            let ok = ops::test(&m, &Limits::default(), None).map(|v| v["ok"] == true).unwrap_or(false);
            if ok {
                let dest = d.path().join("x");
                let _ = fs::remove_dir_all(&dest);
                let same = ops::extract(&m, &dest, &Limits::default(), None).is_ok()
                    && fs::read_to_string(dest.join("in/t.txt")).map(|t| t == text).unwrap_or(false);
                if !same {
                    undetected_wrong += 1;
                }
            }
        }
        assert_eq!(undetected_wrong, 0, "{fmt}: faux positifs d'intégrité");
    }
}

#[test]
fn plain_tar_test_warns_that_data_has_no_checksum() {
    let d = tempfile::tempdir().unwrap();
    let src = d.path().join("in");
    fs::create_dir_all(&src).unwrap();
    fs::write(src.join("a.txt"), b"abc").unwrap();
    let arc = d.path().join("a.tar");
    ops::create(&arc, &[src], "tar", None).unwrap();
    let v = ops::test(&arc, &Limits::default(), None).unwrap();
    assert_eq!(v["ok"], true);
    assert!(v["warning"].as_str().unwrap().contains("aucune somme de contrôle"));
}
