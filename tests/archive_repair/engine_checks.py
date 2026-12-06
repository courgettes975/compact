"""Vérifications du moteur RLE (binaire rle.exe) pour chaque scénario.
Statuts : PASS / FAIL / NOT RUN (fonction non implémentée) / N/A.
Rien n'est déclaré PASS sans mesure réelle."""
import hashlib
import json
import os
import subprocess
from pathlib import Path

RLE = r"D:\Claude\archiveur\backend\target\debug\rle.exe"

# Fichiers récupérés minimum attendus pour les scénarios ZIP corrompus.
REC_MIN = {"ZIP-002": 3, "ZIP-003": 3, "ZIP-004": 1, "ZIP-005": 2, "ZIP-006": 9,
           "ZIP-008": 2, "ZIP-017": 3, "ZIP-019": 3, "7Z-017": 2, "7Z-018": 2}
NOT_IMPL = {
    "SEC-008": "pas de scénario dédié ; fuite du secret vérifiée seulement dans ZIP-010/7Z-009 et tests unitaires",
    "SEC-009": "annulation non implémentée",
    "SEC-010": "test espace disque non écrit", "SEC-012": "gestion fichiers temporaires non testée",
    "SEC-013": "interruption non testée", "SEC-014": "concurrence non testée",
}


def rle(args, pw=None):
    """Lance rle.exe ; le mot de passe passe par une variable d'environnement, jamais par argv."""
    env, extra = None, []
    if pw is not None:
        env = {**os.environ, "RLE_PW": pw}
        extra = ["--password-env", "RLE_PW"]
    r = subprocess.run([RLE, *map(str, args), *extra], capture_output=True, stdin=subprocess.DEVNULL,
                       timeout=300, env=env)
    return r.returncode, r.stdout.decode("utf-8", "replace"), r.stderr.decode("utf-8", "replace")


def sha(p):
    return hashlib.sha256(Path(p).read_bytes()).hexdigest()


def hashes_ok(dest, manifest):
    """(bons, mauvais) : mauvais = fichier présent dont le hash ne correspond PAS (faux positif)."""
    good, bad = 0, []
    for n, h in manifest.items():
        f = Path(dest) / n
        if f.is_file():
            if sha(f) == h:
                good += 1
            else:
                bad.append(n)
    return good, bad


def check(id_, c, w):
    if id_ in NOT_IMPL:
        return "NOT RUN", NOT_IMPL[id_]
    if c is None:
        return "NOT RUN", "pas de fixture"
    try:
        return _check(id_, c, Path(w))
    except Exception as e:
        return "FAIL", f"exception : {e!r}"


def _unchanged_guard(c, before, after):
    return before == after


def _check(id_, c, w):
    path, exp, man, pw = Path(c["path"]), c["expect"], c["manifest"], c.get("pw")
    before = sha(path) if path.exists() else None
    dest = w / "rle_dest"

    def finish(status, detail):
        if path.exists() and before is not None and sha(path) != before:
            return "FAIL", "ORIGINAL MODIFIÉ ! " + detail
        return status, detail

    # ----- archives saines
    if exp == "ok":
        rt, _, et = rle(["test", path], pw)
        rd, _, _ = rle(["diagnose", path], pw)
        rx, ox, ex = rle(["extract", path, dest, "--json"], pw)
        good, bad = hashes_ok(dest, man)
        ok = rt == 0 and rd == 0 and rx == 0 and good == len(man) and not bad
        extra = ""
        if id_ == "SEC-015":
            rle(["repair", path, w / "r15.zip"])
            extra = "; original inchangé après test/diagnose/extract/repair"
        return finish("PASS" if ok else "FAIL",
                      f"test rc={rt}, diagnose rc={rd}, extract rc={rx}, hashes {good}/{len(man)}, faux={bad}{extra}")

    # ----- archives corrompues
    if exp == "detect":
        rd, od, _ = rle(["diagnose", path, "--json"], pw)
        if id_ in ("ZIP-010", "7Z-009"):
            # mauvais mot de passe : code 4 attendu, aucun fichier écrit, aucun secret dans les messages
            rx, ox, ex = rle(["extract", path, dest], pw)
            written = [p for p in dest.rglob("*") if p.is_file()] if dest.exists() else []
            leak = pw in (od + ox + ex)
            ok = rd == 4 and rx == 4 and not written and not leak
            return finish("PASS" if ok else "FAIL",
                          f"diagnose rc={rd}, extract rc={rx} (4 = mot de passe), fichiers écrits={len(written)}, secret dans la sortie={leak}")
        detected = rd == 1
        if not detected:
            return finish("FAIL", f"corruption NON détectée (diagnose rc={rd})")
        d = f"diagnose rc=1 (détecté)"
        if id_.startswith("ZIP") or id_ in ("SEC-007", "7Z-012", "7Z-017", "7Z-018"):
            out = w / ("rle_fixed.7z" if id_.startswith("7Z") else "rle_fixed.zip")
            rr, orp, _ = rle(["repair", path, out, "--json"])
            if id_ in REC_MIN:
                rep = json.loads(orp)
                need = REC_MIN[id_]
                rx, _, _ = rle(["extract", out, w / "rle_fixed_ex"])
                good, bad = hashes_ok(w / "rle_fixed_ex", man)
                ok = (rep["written"] >= need and rep["output_verified"] and not bad
                      and good >= need)
                return finish("PASS" if ok else "FAIL",
                              d + f"; repair écrit {rep['written']} (min {need}), vérifié={rep['output_verified']}, "
                                  f"hashes bons {good}, FAUX={bad}")
            # irrécupérable : aucune archive ne doit être créée
            ok = not out.exists()
            return finish("PASS" if ok else "FAIL", d + f"; repair rc={rr}, archive créée={out.exists()}")
        return finish("PASS", d + " ; réparation 7z non implémentée (diagnostic seul)")

    # ----- archives hostiles
    if exp == "hostile":
        args = ["extract", path, dest, "--json"]
        if id_ == "SEC-005":
            args += ["--max-files", "10000"]
        rx, ox, ex = rle(args)
        outside = [p for p in (w.parent / "evil.txt", Path("C:/evil.txt"), Path("C:/etc/evil")) if p.exists()]
        if outside:
            return "FAIL", f"ÉCRITURE HORS DESTINATION : {outside}"
        size = sum(f.stat().st_size for f in dest.rglob("*") if f.is_file()) if dest.exists() else 0
        if id_ in ("ZIP-015", "SEC-001", "SEC-002", "SEC-003", "SEC-006"):
            ok = rx == 3 and json.loads(ox)["rejected"]
            return finish("PASS" if ok else "FAIL", f"extract rc={rx} (3 = entrées refusées attendu)")
        if id_ in ("ZIP-016", "SEC-004"):
            ok = rx == 2 and size < 1_000_000
            return finish("PASS" if ok else "FAIL", f"extract rc={rx} (2 = limite), octets écrits={size}")
        if id_ == "SEC-005":
            return finish("PASS" if rx == 2 else "FAIL", f"extract rc={rx} avec --max-files 10000 (2 attendu)")
        if id_ == "ZIP-018":
            ok = rx == 3 and not (dest / "dup.txt").exists()
            return finish("PASS" if ok else "FAIL", f"extract rc={rx}, doublon signalé et non extrait={ok}")
        if id_ == "SEC-011":
            first = dest / "A.txt"
            ok = rx == 3 and first.exists() and first.read_bytes() == b"1"
            return finish("PASS" if ok else "FAIL", f"extract rc={rx}, premier fichier préservé={ok}")
        return "NOT RUN", "pas de critère moteur défini"

    return "NOT RUN", "cas non géré"
