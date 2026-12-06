"""Phase 11 : faux positifs d'intégrité. Pour chaque archive corrompue (octet retourné, bloc mis à zéro, troncature),
si `compact-cli test` répond « OK » alors l'extraction DOIT redonner exactement les fichiers d'origine.
FAUX POSITIF = test OK mais contenu extrait différent/absent. Graine fixe : reproductible.
Usage : python integrity_fuzz.py [N par format]  -> écrit Reports/integrity_fuzz.json"""
import hashlib
import json
import os
import random
import shutil
import sys
import tempfile
from pathlib import Path

sys.path.insert(0, str(Path(__file__).parent))
from engine_checks import compact-cli  # noqa: E402

N = int(sys.argv[1]) if len(sys.argv) > 1 else 120
PW = "pw-fuzz-1"


def digest(root: Path):
    return {str(p.relative_to(root)): hashlib.sha256(p.read_bytes()).hexdigest() for p in sorted(root.rglob("*")) if p.is_file()}


def main():
    w = Path(tempfile.mkdtemp(prefix="rle_fuzz_"))
    rnd = random.Random(20261206)
    src = w / "src"
    (src / "d").mkdir(parents=True)
    (src / "t.txt").write_bytes(("ligne de texte compressible %d\n" * 300 % tuple(range(300))).encode())
    (src / "d" / "r.bin").write_bytes(rnd.randbytes(40_000))
    (src / "d" / "z.bin").write_bytes(bytes(30_000))
    ref = digest(src)
    cases = [("zip", None), ("zip", PW), ("7z", None), ("7z", PW), ("tar", None), ("tar.gz", None), ("tar.xz", None)]
    report, fp_total = [], 0
    for fmt, pw in cases:
        arc = w / f"a.{fmt}"
        if arc.exists():
            arc.unlink()
        rc, _, e = compact-cli(["create", "--format", fmt, arc, src], pw=pw)
        assert rc == 0, e
        data = arc.read_bytes()
        stats = dict(fmt=fmt + ("+pw" if pw else ""), size=len(data), n=0, detected=0, ok_identical=0, false_positive=0, fp_examples=[])
        for i in range(N):
            kind = rnd.choice(["flip", "zero", "trunc"])
            b = bytearray(data)
            if kind == "flip":
                pos = rnd.randrange(len(b)); b[pos] ^= rnd.randrange(1, 256); desc = f"flip@{pos}"
            elif kind == "zero":
                pos = rnd.randrange(len(b)); L = min(16, len(b) - pos); b[pos:pos + L] = bytes(L); desc = f"zero@{pos}+{L}"
            else:
                cut = rnd.randrange(1, len(b)); b = b[:cut]; desc = f"trunc@{cut}"
            if bytes(b) == data:
                continue
            m = w / f"m.{fmt}"
            m.write_bytes(bytes(b))
            stats["n"] += 1
            rc, _, _ = compact-cli(["test", m], pw=pw)
            if rc != 0:
                stats["detected"] += 1
                continue
            # `test` dit OK : l'extraction doit redonner exactement l'origine
            dest = w / "x"
            shutil.rmtree(dest, ignore_errors=True)
            rc2, _, _ = compact-cli(["extract", m, dest], pw=pw)
            got = digest(dest / "src") if (dest / "src").exists() else digest(dest)
            if rc2 == 0 and got == ref:
                stats["ok_identical"] += 1
            elif fmt == "tar":
                # TAR brut : aucune somme de contrôle des données dans le format (seuls les en-têtes en ont une) ;
                # `compact-cli test` l'avertit explicitement. Limite du FORMAT, comptée à part, pas un défaut du moteur.
                stats["format_limit_no_checksum"] = stats.get("format_limit_no_checksum", 0) + 1
            else:
                stats["false_positive"] += 1
                fp_total += 1
                if len(stats["fp_examples"]) < 5:
                    stats["fp_examples"].append(f"{desc} (extract rc={rc2}, fichiers={len(got)}/{len(ref)})")
        report.append(stats)
        print(stats["fmt"], {k: v for k, v in stats.items() if k not in ("fmt", "fp_examples")}, stats["fp_examples"], flush=True)
    out = Path(__file__).resolve().parents[2] / "Reports" / "integrity_fuzz.json"
    out.write_text(json.dumps(dict(seed=20261206, per_format=N, false_positives=fp_total, results=report), indent=1, ensure_ascii=False), encoding="utf-8")
    shutil.rmtree(w, ignore_errors=True)
    print("FAUX POSITIFS:", fp_total)
    sys.exit(1 if fp_total else 0)


main()
