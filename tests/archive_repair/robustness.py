"""Phase 11 : scénarios de robustesse du moteur (SEC-008, 009, 010, 012, 013, 014) exécutés sur le vrai binaire.
Chaque fonction renvoie (statut, détail) ; jamais PASS sans mesure."""
import hashlib
import os
import shutil
import signal
import subprocess
import sys
import tempfile
import time
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

SECRET = "S3cr3t-Pw!-9f2a"


def _rle():
    from engine_checks import Compact
    return Compact


def run(args, env_extra=None, timeout=300):
    env = {**os.environ, **(env_extra or {})}
    r = subprocess.run([_rle(), *map(str, args)], capture_output=True, stdin=subprocess.DEVNULL, timeout=timeout, env=env)
    return r.returncode, r.stdout.decode("utf-8", "replace"), r.stderr.decode("utf-8", "replace")


def tree(root: Path, n=3, size=400_000, seed=1):
    root.mkdir(parents=True, exist_ok=True)
    import random
    rnd = random.Random(seed)
    for i in range(n):
        (root / f"f{i}.bin").write_bytes(rnd.randbytes(size))
    return root


def digest(root: Path):
    return {str(p.relative_to(root)): hashlib.sha256(p.read_bytes()).hexdigest() for p in sorted(root.rglob("*")) if p.is_file()}


def sec008(w: Path):
    """Le mot de passe n'apparaît ni dans les sorties (texte/JSON/erreurs), ni dans l'archive claire, ni dans argv."""
    src = tree(w / "s8in", 1, 50_000)
    (src / "note.txt").write_text("contenu confidentiel SEC008")
    leaks = []
    env = {"COMPACT_PW": SECRET}
    for fmt in ("zip", "7z"):
        arc = w / f"s8.{fmt}"
        steps = [
            ["create", "--format", fmt, arc, src, "--password-env", "COMPACT_PW"],
            ["list", arc, "--password-env", "COMPACT_PW"],
            ["test", arc, "--password-env", "COMPACT_PW", "--json"],
            ["extract", arc, w / f"s8out-{fmt}", "--password-env", "COMPACT_PW"],
            ["diagnose", arc, "--password-env", "COMPACT_PW", "--json"],
            ["extract", arc, w / f"s8bad-{fmt}", "--password-env", "COMPACT_BAD"],
        ]
        for a in steps:
            e = env | {"COMPACT_BAD": "mauvais-mdp-xyz"}
            rc, o, er = run(a, e)
            if SECRET in o or SECRET in er:
                leaks.append(f"{fmt} {a[0]} : secret dans la sortie")
        if arc.exists() and SECRET.encode() in arc.read_bytes():
            leaks.append(f"{fmt} : secret dans l'archive")
        if arc.exists() and b"contenu confidentiel SEC008" in arc.read_bytes():
            leaks.append(f"{fmt} : contenu en clair dans l'archive")
    # aucun fichier créé ne contient le secret
    for p in w.rglob("*"):
        if p.is_file() and p.stat().st_size < 5_000_000 and SECRET.encode() in p.read_bytes():
            leaks.append(f"secret dans {p.name}")
    return ("FAIL", "; ".join(leaks)) if leaks else ("PASS", "secret absent des sorties, des archives et des fichiers (zip + 7z ; mot de passe par env)")


def _spawn_big_create(w: Path, fmt: str, mb: int):
    src = w / "big"
    src.mkdir(parents=True, exist_ok=True)
    for i in range(mb // 10):
        (src / f"b{i}.bin").write_bytes(os.urandom(10_000_000))
    out = w / f"big.{fmt}"
    flags = subprocess.CREATE_NEW_PROCESS_GROUP if os.name == "nt" else 0
    p = subprocess.Popen([_rle(), "create", "--format", fmt, str(out), str(src)], stdout=subprocess.PIPE, stderr=subprocess.PIPE,
                         stdin=subprocess.DEVNULL, creationflags=flags)
    t0 = time.time()
    while time.time() - t0 < 60 and p.poll() is None and not (out.exists() and out.stat().st_size > 200_000):
        time.sleep(0.05)
    return p, out, src


def sec009(w: Path):
    """Ctrl-C/Ctrl-Break pendant `create` : code 5, aucune archive partielle, entrées intactes."""
    res = []
    for fmt in ("zip", "7z"):
        d = w / fmt
        p, out, src = _spawn_big_create(d, fmt, 80)
        before = digest(src)
        if p.poll() is not None:
            res.append(f"{fmt}: terminé trop vite pour être annulé"); continue
        p.send_signal(signal.CTRL_BREAK_EVENT if os.name == "nt" else signal.SIGINT)
        try:
            rc = p.wait(timeout=60)
        except subprocess.TimeoutExpired:
            p.kill(); res.append(f"{fmt}: pas arrêté en 60 s après annulation"); continue
        err = p.stderr.read().decode("utf-8", "replace")
        if rc != 5 or out.exists() or digest(src) != before:
            res.append(f"{fmt}: rc={rc} (5 attendu), archive partielle={out.exists()}, entrées intactes={digest(src)==before} ; {err.strip()[:120]}")
    return ("FAIL", "; ".join(res)) if res else ("PASS", "annulation (Ctrl-Break/SIGINT) pendant create zip et 7z : rc=5, aucune archive partielle, entrées intactes")


def sec013(w: Path):
    """Arrêt brutal (kill) pendant `create` : entrées intactes, l'archive partielle n'est JAMAIS acceptée."""
    notes = []
    for fmt in ("zip", "7z"):
        d = w / fmt
        p, out, src = _spawn_big_create(d, fmt, 80)
        before = digest(src)
        if p.poll() is not None:
            return "FAIL", f"{fmt}: terminé avant le kill (test non significatif)"
        p.kill(); p.wait()
        if digest(src) != before:
            return "FAIL", f"{fmt}: entrées modifiées"
        if out.exists():
            rc, o, e = run(["test", out])
            if rc == 0:
                return "FAIL", f"{fmt}: l'archive tronquée a passé `test`"
            rc2, _, _ = run(["diagnose", out, "--json"])
            if rc2 not in (0, 1, 2, 3):
                return "FAIL", f"{fmt}: diagnose a planté (rc={rc2})"
            notes.append(f"{fmt}: partielle laissée ({out.stat().st_size} o), test rc={rc}")
        else:
            notes.append(f"{fmt}: aucune sortie")
    return "PASS", "kill brutal : entrées intactes, archive tronquée rejetée par `test`, diagnose sans plantage ; " + " | ".join(notes) + " (une archive partielle PEUT rester : impossible à nettoyer après un kill)"


def sec012(w: Path):
    """Aucun fichier/dossier temporaire ne reste après modify, extract --only, bench, volumes .001."""
    tmp = w / "tmpdir"
    tmp.mkdir()
    env = {"TEMP": str(tmp), "TMP": str(tmp), "TMPDIR": str(tmp)}
    src = tree(w / "t12in", 2, 100_000)
    arc = w / "t12.zip"
    run(["create", "--format", "zip", arc, src])
    steps = [
        ["modify", arc, w / "t12m.zip", "--remove", "t12in/f0.bin"],
        ["extract", arc, w / "t12x", "--only", "t12in/f1.bin"],
        ["bench", src, "--runs", "1"],
        ["split", arc, "100000"],
        ["modify", arc, w / "t12bad.zip", "--remove", "n-existe-pas"],  # échec attendu : rien ne doit rester
    ]
    for a in steps:
        run(a, env)
    # lecture d'une archive en volumes (.001) : jointure temporaire
    vol = w / "t12.zip.001"
    if vol.exists():
        run(["list", vol], env)
        run(["test", vol], env)
    left = [str(p.relative_to(tmp)) for p in tmp.rglob("*")]
    return ("FAIL", f"restes temporaires : {left}") if left else ("PASS", "TEMP vide après modify (ok + échec), extract --only, bench, split, lecture .001")


def sec014(w: Path):
    """4 extractions simultanées dans le même dossier ; 4 créations simultanées vers la même sortie."""
    src = tree(w / "c14in", 3, 300_000)
    arc = w / "c14.zip"
    run(["create", "--format", "zip", arc, src])
    ref = digest(src)
    dest = w / "c14dest"
    with ThreadPoolExecutor(4) as ex:
        rcs = list(ex.map(lambda _: run(["extract", arc, dest])[0], range(4)))
    got = digest(dest / "c14in") if (dest / "c14in").exists() else {}
    bad_rc = [r for r in rcs if r not in (0, 3)]
    if bad_rc or got != {k: v for k, v in ref.items()}:
        return "FAIL", f"extractions concurrentes : rc={rcs}, contenu identique={got == ref}"
    out = w / "race.zip"
    with ThreadPoolExecutor(4) as ex:
        rcs2 = list(ex.map(lambda _: run(["create", "--format", "zip", out, src])[0], range(4)))
    rc_t, _, _ = run(["test", out])
    if rcs2.count(0) != 1 or rc_t != 0:
        return "FAIL", f"créations concurrentes : rc={rcs2}, test={rc_t}"
    return "PASS", f"extractions concurrentes rc={rcs} (contenu identique, aucun écrasement) ; créations concurrentes rc={rcs2} (un seul gagnant, archive valide)"


def sec010(w: Path):
    """Disque plein : exécuté dans Docker (tmpfs de 3 Mio) car non reproductible portablement ici."""
    if os.environ.get("COMPACT_MATRIX_DOCKER") != "1":
        return "NOT RUN", "exécuté par tests/debian/disk-full.sh (Docker, tmpfs) ; activer COMPACT_MATRIX_DOCKER=1 pour l'appeler depuis la matrice"
    if not shutil.which("docker"):
        return "NOT RUN", "docker absent"
    root = Path(__file__).resolve().parents[2]
    r = subprocess.run(["sh", str(root / "tests/debian/disk-full.sh")], capture_output=True, timeout=1500, env={**os.environ, "MSYS_NO_PATHCONV": "1"})
    out = r.stdout.decode("utf-8", "replace")
    return ("PASS", "disque plein (tmpfs) : " + out.strip().splitlines()[-1]) if r.returncode == 0 else ("FAIL", out[-400:] + r.stderr.decode("utf-8", "replace")[-300:])


HANDLERS = {"SEC-008": sec008, "SEC-009": sec009, "SEC-010": sec010, "SEC-012": sec012, "SEC-013": sec013, "SEC-014": sec014}
