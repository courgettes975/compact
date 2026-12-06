"""Harnais des scénarios ZIP / 7z / SEC (RAR exclu sur décision de l'utilisateur).

Honnêteté : aucun moteur Compact n'existe encore. Ce harnais mesure deux choses réelles :
  1. la fixture est générée de façon déterministe ;
  2. l'ORACLE (7-Zip 7z.exe) se comporte comme attendu (archive saine -> OK + hashes ;
     archive corrompue -> erreur détectée ; archives hostiles -> structure valide).
Le comportement du moteur (diagnostic / réparation / protections) reste BLOCKED.
"""
import hashlib
import json
import os
import random
import shutil
import struct
import subprocess
import tempfile
import zipfile
from pathlib import Path

SEVENZ = r"C:\Program Files\7-Zip\7z.exe"
PW = "Secret#123"
SCEN = {}


def sc(id_, title):
    def deco(fn):
        SCEN[id_] = (title, fn)
        return fn
    return deco


def sha(b):
    return hashlib.sha256(b).hexdigest()


def sha_file(p):
    return sha(Path(p).read_bytes())


def data_files(seed, n=3, size=8192, names=None):
    rng = random.Random(seed)
    names = names or [f"file{i}.bin" for i in range(n)]
    return {nm: bytes(rng.choices(range(16), k=size)) for nm in names}


def manifest(files):
    return {k: sha(v) for k, v in files.items()}


def run7z(args, cwd=None):
    r = subprocess.run([SEVENZ, *args], cwd=cwd, capture_output=True,
                       stdin=subprocess.DEVNULL, timeout=300)
    return r.returncode, r.stdout.decode("utf-8", "replace")


def make_7z(w, name, files, *opts):
    src = w / f"src_{name}"
    src.mkdir()
    for k, v in files.items():
        (src / k).write_bytes(v)
    out = w / name
    rc, o = run7z(["a", "-y", str(out), "*", *opts], cwd=src)
    assert rc == 0, o
    return out


def make_zip(w, name, files, comp=zipfile.ZIP_STORED, force64=False):
    out = w / name
    with zipfile.ZipFile(out, "w", comp) as z:
        for n, d in files.items():
            zi = zipfile.ZipInfo(n, date_time=(2024, 1, 1, 0, 0, 0))
            zi.compress_type = comp
            with z.open(zi, "w", force_zip64=force64) as f:
                f.write(d)
    return out


def flip(path, off):
    b = bytearray(Path(path).read_bytes())
    b[off] ^= 0xFF
    Path(path).write_bytes(bytes(b))


def overwrite(path, off, data):
    b = bytearray(Path(path).read_bytes())
    b[off:off + len(data)] = data
    Path(path).write_bytes(bytes(b))


def truncate(path, n):
    b = Path(path).read_bytes()
    Path(path).write_bytes(b[:n])


def zip_info(path):
    with zipfile.ZipFile(path) as z:
        infos = [(i.filename, i.header_offset) for i in z.infolist()]
        sd = z.start_dir
    buf = Path(path).read_bytes()
    res = []
    for n, off in infos:
        nl, el = struct.unpack("<HH", buf[off + 26:off + 30])
        res.append((n, off, off + 30 + nl + el))
    return res, sd


def sevenz_hdr(path):
    b = Path(path).read_bytes()
    off, size = struct.unpack("<QQ", b[12:28])
    return 32 + off, size


def case(path, expect, files=None, pw=None, partial_min=None):
    return dict(path=path, expect=expect, manifest=manifest(files) if files else {},
                pw=pw, partial_min=partial_min)


# ------------------------------- ZIP --------------------------------------
@sc("ZIP-001", "ZIP sain")
def _(w):
    f = data_files(1)
    return case(make_zip(w, "a.zip", f, zipfile.ZIP_DEFLATED), "ok", f)


@sc("ZIP-002", "Répertoire central supprimé")
def _(w):
    f = data_files(2)
    p = make_zip(w, "a.zip", f)
    truncate(p, zip_info(p)[1])
    return case(p, "detect", f)


@sc("ZIP-003", "Répertoire central corrompu")
def _(w):
    f = data_files(3)
    p = make_zip(w, "a.zip", f)
    overwrite(p, zip_info(p)[1], b"\xFF" * 16)
    return case(p, "detect", f)


@sc("ZIP-004", "Archive tronquée")
def _(w):
    f = data_files(4)
    p = make_zip(w, "a.zip", f)
    truncate(p, int(p.stat().st_size * 0.6))
    return case(p, "detect", f)


@sc("ZIP-005", "CRC incorrect")
def _(w):
    f = data_files(5)
    p = make_zip(w, "a.zip", f)
    flip(p, zip_info(p)[0][1][2] + 10)
    return case(p, "detect", f)


@sc("ZIP-006", "Fichier corrompu parmi dix")
def _(w):
    f = data_files(6, n=10)
    p = make_zip(w, "a.zip", f)
    flip(p, zip_info(p)[0][5][2] + 10)
    return case(p, "detect", f, partial_min=9)


@sc("ZIP-007", "ZIP64 sain (champs ZIP64 locaux forcés)")
def _(w):
    f = data_files(7)
    return case(make_zip(w, "a.zip", f, force64=True), "ok", f)


@sc("ZIP-008", "ZIP64 corrompu (données ; EOCD64 non couvert)")
def _(w):
    f = data_files(8)
    p = make_zip(w, "a.zip", f, force64=True)
    flip(p, zip_info(p)[0][0][2] + 10)
    return case(p, "detect", f)


@sc("ZIP-009", "ZIP chiffré AES-256")
def _(w):
    f = data_files(9)
    p = make_7z(w, "a.zip", f, "-tzip", f"-p{PW}", "-mem=AES256")
    return case(p, "ok", f, pw=PW)


@sc("ZIP-010", "Mot de passe incorrect")
def _(w):
    f = data_files(10)
    p = make_7z(w, "a.zip", f, "-tzip", f"-p{PW}", "-mem=AES256")
    return case(p, "detect", pw="mauvais")


@sc("ZIP-011", "Multivolume complet")
def _(w):
    f = data_files(11, n=3, size=6000)
    p = make_7z(w, "a.zip", f, "-tzip", "-mx=0", "-v4k")
    return case(Path(str(p) + ".001"), "ok", f)


@sc("ZIP-012", "Volume manquant")
def _(w):
    f = data_files(12, n=3, size=6000)
    p = make_7z(w, "a.zip", f, "-tzip", "-mx=0", "-v4k")
    Path(str(p) + ".002").unlink()
    return case(Path(str(p) + ".001"), "detect")


@sc("ZIP-013", "Fichier vide")
def _(w):
    f = data_files(13, n=1)
    f["vide.txt"] = b""
    return case(make_zip(w, "a.zip", f), "ok", f)


@sc("ZIP-014", "Noms Unicode")
def _(w):
    f = data_files(14, names=["été_日本語.bin", "Ünï côdé.txt", "dir/ß.bin"])
    return case(make_zip(w, "a.zip", f, zipfile.ZIP_DEFLATED), "ok", f)


@sc("ZIP-015", "Traversée de répertoires (fixture hostile)")
def _(w):
    f = {"../evil.txt": b"x", "ok.txt": b"y"}
    return case(make_zip(w, "a.zip", f), "hostile")


@sc("ZIP-016", "Zip bomb (64 Mo de zéros)")
def _(w):
    return case(make_zip(w, "a.zip", {"zeros.bin": bytes(64 * 1024 * 1024)}, zipfile.ZIP_DEFLATED), "hostile")


@sc("ZIP-017", "En-tête local corrompu")
def _(w):
    f = data_files(17)
    p = make_zip(w, "a.zip", f)
    overwrite(p, zip_info(p)[0][1][1], b"\x00\x00\x00\x00")
    return case(p, "detect", f)


@sc("ZIP-018", "Entrées dupliquées")
def _(w):
    p = w / "a.zip"
    import warnings
    with warnings.catch_warnings():
        warnings.simplefilter("ignore")
        with zipfile.ZipFile(p, "w") as z:
            z.writestr("dup.txt", b"un")
            z.writestr("dup.txt", b"deux")
    return case(p, "hostile")


@sc("ZIP-019", "Archive reconstruite (fixture : répertoire central supprimé)")
def _(w):
    f = data_files(19)
    p = make_zip(w, "a.zip", f)
    truncate(p, zip_info(p)[1])
    return case(p, "detect", f)


@sc("ZIP-020", "Réparation impossible (données aléatoires)")
def _(w):
    p = w / "a.zip"
    p.write_bytes(random.Random(20).randbytes(5000))
    return case(p, "detect")


# -------------------------------- 7Z --------------------------------------
@sc("7Z-001", "Archive saine")
def _(w):
    f = data_files(101)
    return case(make_7z(w, "a.7z", f), "ok", f)


@sc("7Z-002", "En-tête initial corrompu")
def _(w):
    p = make_7z(w, "a.7z", data_files(102))
    overwrite(p, 12, b"\xFF" * 20)
    return case(p, "detect")


@sc("7Z-003", "En-tête suivant corrompu")
def _(w):
    p = make_7z(w, "a.7z", data_files(103))
    o, _s = sevenz_hdr(p)
    overwrite(p, o + 2, b"\xFF" * 8)
    return case(p, "detect")


@sc("7Z-004", "CRC incorrect (solide, bloc de données)")
def _(w):
    p = make_7z(w, "a.7z", data_files(104))
    flip(p, 40)
    return case(p, "detect")


@sc("7Z-005", "Non solide corrompu")
def _(w):
    f = data_files(105)
    p = make_7z(w, "a.7z", f, "-ms=off", "-mx=0")
    flip(p, 32 + 8192 + 10)
    return case(p, "detect", f)


@sc("7Z-006", "Solide corrompu")
def _(w):
    p = make_7z(w, "a.7z", data_files(106), "-ms=on")
    flip(p, 36)
    return case(p, "detect")


@sc("7Z-007", "Archive tronquée")
def _(w):
    p = make_7z(w, "a.7z", data_files(107))
    truncate(p, int(p.stat().st_size * 0.6))
    return case(p, "detect")


@sc("7Z-008", "Archive chiffrée (AES-256)")
def _(w):
    f = data_files(108)
    return case(make_7z(w, "a.7z", f, f"-p{PW}"), "ok", f, pw=PW)


@sc("7Z-009", "Mot de passe incorrect")
def _(w):
    p = make_7z(w, "a.7z", data_files(109), f"-p{PW}")
    return case(p, "detect", pw="mauvais")


@sc("7Z-010", "En-tête chiffré endommagé")
def _(w):
    p = make_7z(w, "a.7z", data_files(110), f"-p{PW}", "-mhe=on")
    o, _s = sevenz_hdr(p)
    overwrite(p, o + 2, b"\xFF" * 8)
    return case(p, "detect", pw=PW)


@sc("7Z-011", "Multivolume complet")
def _(w):
    f = data_files(111, n=3, size=6000)
    p = make_7z(w, "a.7z", f, "-mx=0", "-v4k")
    return case(Path(str(p) + ".001"), "ok", f)


@sc("7Z-012", "Volume manquant")
def _(w):
    p = make_7z(w, "a.7z", data_files(112, n=3, size=6000), "-mx=0", "-v4k")
    Path(str(p) + ".002").unlink()
    return case(Path(str(p) + ".001"), "detect")


@sc("7Z-013", "Fichier vide")
def _(w):
    f = data_files(113, n=1)
    f["vide.txt"] = b""
    return case(make_7z(w, "a.7z", f), "ok", f)


@sc("7Z-014", "Noms Unicode")
def _(w):
    f = data_files(114, names=["été_日本語.bin", "Ünï côdé.txt", "ß.bin"])
    return case(make_7z(w, "a.7z", f), "ok", f)


@sc("7Z-015", "Archive imbriquée")
def _(w):
    inner_files = data_files(115)
    inner = make_7z(w, "inner.7z", inner_files)
    ib = inner.read_bytes()
    p = make_7z(w, "a.7z", {"inner.7z": ib})
    return case(p, "ok", {"inner.7z": ib})


@sc("7Z-016", "Métadonnées irrécupérables (en-tête suivant mis à zéro)")
def _(w):
    p = make_7z(w, "a.7z", data_files(116))
    o, s = sevenz_hdr(p)
    overwrite(p, o, bytes(s))
    return case(p, "detect")


@sc("7Z-017", "Flux indépendant intact (non solide, 1 fichier corrompu)")
def _(w):
    f = data_files(117)
    p = make_7z(w, "a.7z", f, "-ms=off", "-mx=0")
    flip(p, 32 + 8192 + 10)
    return case(p, "detect", f, partial_min=2)


@sc("7Z-018", "Fichier partiellement décodé (solide copie, dernier corrompu)")
def _(w):
    f = data_files(118)
    p = make_7z(w, "a.7z", f, "-ms=on", "-mx=0")
    flip(p, 32 + 2 * 8192 + 10)
    return case(p, "detect", f, partial_min=2)


@sc("7Z-019", "Nouvelle archive vérifiable (fixture saine)")
def _(w):
    f = data_files(119)
    return case(make_7z(w, "a.7z", f), "ok", f)


@sc("7Z-020", "Données irrécupérables (aléatoires)")
def _(w):
    p = w / "a.7z"
    p.write_bytes(b"7z\xBC\xAF\x27\x1C" + random.Random(120).randbytes(5000))
    return case(p, "detect")


# ------------------------------- SEC --------------------------------------
@sc("SEC-001", "Traversée de répertoires")
def _(w):
    return case(make_zip(w, "a.zip", {"../../evil.txt": b"x"}), "hostile")


@sc("SEC-002", "Chemin absolu")
def _(w):
    return case(make_zip(w, "a.zip", {"/etc/evil": b"x", "C:/evil.txt": b"y"}), "hostile")


@sc("SEC-003", "Lien symbolique malveillant")
def _(w):
    p = w / "a.zip"
    with zipfile.ZipFile(p, "w") as z:
        zi = zipfile.ZipInfo("lien", date_time=(2024, 1, 1, 0, 0, 0))
        zi.create_system = 3
        zi.external_attr = 0o120777 << 16
        z.writestr(zi, "../../../etc/passwd")
    return case(p, "hostile")


@sc("SEC-004", "Zip bomb")
def _(w):
    return case(make_zip(w, "a.zip", {"zeros.bin": bytes(64 * 1024 * 1024)}, zipfile.ZIP_DEFLATED), "hostile")


@sc("SEC-005", "Nombre excessif de fichiers (20 000)")
def _(w):
    p = w / "a.zip"
    with zipfile.ZipFile(p, "w") as z:
        for i in range(20000):
            z.writestr(f"f{i}", b"")
    return case(p, "hostile")


@sc("SEC-006", "Profondeur excessive (200 niveaux)")
def _(w):
    return case(make_zip(w, "a.zip", {"a/" * 200 + "f.txt": b"x"}), "hostile")


@sc("SEC-007", "Archive malformée")
def _(w):
    p = w / "a.zip"
    p.write_bytes(b"PK\x03\x04" + random.Random(7).randbytes(3000))
    return case(p, "detect")


@sc("SEC-008", "Secret dans les journaux")
def _(w):
    return None


@sc("SEC-009", "Annulation")
def _(w):
    return None


@sc("SEC-010", "Espace disque insuffisant")
def _(w):
    return None


@sc("SEC-011", "Collision de noms (casse)")
def _(w):
    return case(make_zip(w, "a.zip", {"A.txt": b"1", "a.txt": b"2"}), "hostile")


@sc("SEC-012", "Fichiers temporaires")
def _(w):
    return None


@sc("SEC-013", "Interruption")
def _(w):
    return None


@sc("SEC-014", "Opérations concurrentes")
def _(w):
    return None


@sc("SEC-015", "Préservation de l'original (oracle ne modifie pas)")
def _(w):
    f = data_files(1015)
    p = make_zip(w, "a.zip", f, zipfile.ZIP_DEFLATED)
    c = case(p, "ok", f)
    c["check_unchanged"] = True
    return c


# ----------------------------- évaluation ---------------------------------
def evaluate(id_, w):
    title, fn = SCEN[id_]
    c = fn(w)
    if c is None:
        import engine_checks
        eng, ed = engine_checks.check(id_, None, w)
        return dict(id=id_, title=title, fixture="N/A", detail="pas de fixture archive", engine=eng, engine_detail=ed)
    before = sha_file(c["path"]) if c["path"].exists() else None
    pw = c["pw"] or "x"
    rc, out = run7z(["t", "-y", f"-p{pw}", str(c["path"])])
    ex = w / ("ex_" + id_)
    ex.mkdir()
    rc2, _ = run7z(["x", "-y", f"-p{pw}", f"-o{ex}", str(c["path"])])
    good = 0
    for n, h in c["manifest"].items():
        fp = ex / n
        if fp.is_file() and sha_file(fp) == h:
            good += 1
    exp = c["expect"]
    if exp == "ok":
        ok = rc == 0 and good == len(c["manifest"])
        d = f"7z t rc={rc}; hashes ok {good}/{len(c['manifest'])}"
    elif exp == "detect":
        ok = rc != 0
        d = f"7z t rc={rc} (erreur attendue)"
        if c["partial_min"] is not None:
            ok = ok and good >= c["partial_min"]
            d += f"; fichiers intacts extraits {good} (min {c['partial_min']})"
    else:  # hostile : structure valide lisible
        ok = rc == 0
        d = f"7z t rc={rc} (structure valide attendue)"
    if c.get("check_unchanged"):
        ok = ok and sha_file(c["path"]) == before
        d += "; original inchangé"
    import engine_checks
    eng, ed = engine_checks.check(id_, c, w)
    return dict(id=id_, title=title, fixture="PASS" if ok else "FAIL", detail=d, engine=eng, engine_detail=ed)


def run_all(ids=None):
    res = []
    for id_ in (ids or SCEN):
        w = Path(tempfile.mkdtemp(prefix="rle_" + id_ + "_"))
        try:
            res.append(evaluate(id_, w))
        except Exception as e:  # erreur harnais = FAIL, jamais masquée
            res.append(dict(id=id_, title=SCEN[id_][0], fixture="FAIL", detail=f"exception: {e!r}", engine="FAIL", engine_detail="exception harnais"))
        finally:
            shutil.rmtree(w, ignore_errors=True)
    return res


if __name__ == "__main__":
    root = Path(__file__).resolve().parents[2]
    res = run_all()
    (root / "Reports").mkdir(exist_ok=True)
    (root / "Reports" / "matrix_run.json").write_text(json.dumps(res, ensure_ascii=False, indent=1), encoding="utf-8")
    lines = ["# Matrice des scénarios — exécution réelle",
             "",
             "Oracle : 7-Zip (`7z.exe`) pour la fixture. Moteur Compact : binaire `compact-cli.exe` (Phase 03). NOT RUN = fonction non implémentée.",
             "RAR-001..020 : N/A (hors périmètre, décision utilisateur).", "",
             "| ID | Scénario | Fixture/Oracle | Moteur Compact | Détail moteur |", "|---|---|---|---|---|"]
    for r in res:
        lines.append(f"| {r['id']} | {r['title']} | {r['fixture']} | {r['engine']} | {r['engine_detail']} |")
    for i in range(1, 21):
        lines.append(f"| RAR-{i:03d} | (hors périmètre) | N/A | N/A | exclu par l'utilisateur |")
    (root / "docs" / "REPAIR_TEST_MATRIX.md").write_text("\n".join(lines) + "\n", encoding="utf-8")
    from collections import Counter
    print("fixture", Counter(r["fixture"] for r in res))
    print("moteur", Counter(r["engine"] for r in res))
    for r in res:
        if r["fixture"] == "FAIL" or r["engine"] == "FAIL":
            print("FAIL", r["id"], (r["detail"] + " | " + r["engine_detail"]).encode("ascii", "replace").decode())
