"""Phase 11 : benchmarks réels (binaire release `compact-cli bench`) + 7-Zip sur les MÊMES données, même machine.
Les durées dépendent de la machine ; rien n'est extrapolé. Jeux de données générés localement, reproductibles
(graine fixe pour l'incompressible ; texte = sources Rust du cache cargo ; mixte = binaires du projet + JS).
Usage : python run_bench.py [runs]  -> Benchmarks/bench.json + Benchmarks/BENCHMARKS.md"""
import json, os, platform, random, shutil, subprocess, sys, tempfile, time
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
Compact = ROOT / "backend/target/release/compact-cli.exe"
SEVENZ = Path(r"C:\Program Files\7-Zip\7z.exe")
RUNS = int(sys.argv[1]) if len(sys.argv) > 1 else 3


def total(p):
    return sum(f.stat().st_size for f in Path(p).rglob("*") if f.is_file())


def make_sets(w):
    sets = {}
    t = w / "texte"; t.mkdir()
    reg = Path.home() / ".cargo/registry/src"
    n = 0
    for f in sorted(reg.rglob("*.rs")):
        if n > 40_000_000: break
        d = t / f"{n // 1_000_000:03d}"; d.mkdir(exist_ok=True)
        try: shutil.copy2(f, d / f"{abs(hash(str(f))) % 10**9}_{f.name}"); n += f.stat().st_size
        except OSError: pass
    sets["texte (sources Rust)"] = t
    m = w / "mixte"; m.mkdir()
    for src in [ROOT / "backend/target/release/compact-cli.exe", ROOT / "frontend/src-tauri/target/release/compact-app.exe",
                ROOT / "frontend/src-tauri/target/release/bundle/nsis"]:
        if src.is_file(): shutil.copy2(src, m / src.name)
        elif src.is_dir():
            for f in src.glob("*.exe"): shutil.copy2(f, m / f.name)
    nm = ROOT / "frontend/node_modules/vite"
    if nm.exists(): shutil.copytree(nm, m / "vite", ignore=shutil.ignore_patterns("*.map"))
    shutil.copytree(ROOT / "frontend/src-tauri/icons", m / "icons")
    sets["mixte (binaires + JS + PNG)"] = m
    r = w / "aleatoire"; r.mkdir()
    rnd = random.Random(1)
    for i in range(4): (r / f"r{i}.bin").write_bytes(rnd.randbytes(10_000_000))
    sets["incompressible (aléatoire)"] = r
    return sets


def seven(args):
    t = time.perf_counter()
    subprocess.run([str(SEVENZ), *args], capture_output=True, check=True)
    return (time.perf_counter() - t) * 1000


def main():
    w = Path(tempfile.mkdtemp(prefix="rle_bench_"))
    out = {"machine": {"os": platform.platform(), "cpu": platform.processor(), "cores": os.cpu_count()}, "runs": RUNS, "sets": []}
    for name, d in make_sets(w).items():
        size = total(d)
        r = subprocess.run([str(Compact), "bench", str(d), "--runs", str(RUNS), "--json"], capture_output=True, check=True)
        rle_rows = json.loads(r.stdout)
        rle_rows = rle_rows["results"]
        s7 = []
        for label, a in [("7z mx1", ["-t7z", "-mx=1"]), ("7z mx6", ["-t7z", "-mx=6"]), ("zip mx1", ["-tzip", "-mx=1"]), ("zip mx6", ["-tzip", "-mx=6"])]:
            ts = []
            sz = 0
            for i in range(RUNS):
                o = w / f"s7-{label.replace(' ', '')}-{i}.{a[0][2:]}"
                if o.exists(): o.unlink()
                ts.append(seven(["a", *a, "-bso0", "-bsp0", str(o), str(d / "*")]))
                sz = o.stat().st_size; o.unlink()
            ts.sort()
            s7.append({"label": label, "median_ms": ts[len(ts) // 2], "size": sz})
        out["sets"].append({"name": name, "input_bytes": size, "compact-cli": rle_rows, "sevenzip": s7})
        print(name, size, flush=True)
    (ROOT / "Benchmarks").mkdir(exist_ok=True)
    (ROOT / "Benchmarks/bench.json").write_text(json.dumps(out, indent=1, ensure_ascii=False), encoding="utf-8")
    L = ["# Benchmarks (mesures réelles)", "",
         f"Machine : {out['machine']['os']}, {out['machine']['cores']} cœurs logiques. Binaire `compact-cli` **release**, {RUNS} passes (médiane). "
         "7-Zip = `7z.exe` du système sur les mêmes données. Durées dépendantes de la machine ; une seule machine testée.", ""]
    for s in out["sets"]:
        L += [f"## {s['name']} — {s['input_bytes']/1e6:.1f} Mo", "", "| Moteur | Format/niveau | Taille (Mo) | Ratio | Médiane (ms) | Débit (Mo/s) | Vérifié |", "|---|---|---|---|---|---|---|"]
        for r in s["compact-cli"]:
            sz = r.get("bytes") or 0
            med = r.get("median_ms") or 0
            L.append(f"| Compact | {r['format']} {r['level']} | {sz/1e6:.2f} | {sz/s['input_bytes']:.3f} | {med:.0f} | {(s['input_bytes']/1e6)/(med/1000) if med else 0:.0f} | {r.get('verified')} |")
        for r in s["sevenzip"]:
            L.append(f"| 7-Zip | {r['label']} | {r['size']/1e6:.2f} | {r['size']/s['input_bytes']:.3f} | {r['median_ms']:.0f} | {(s['input_bytes']/1e6)/(r['median_ms']/1000):.0f} | (non relu) |")
        L.append("")
    (ROOT / "Benchmarks/BENCHMARKS.md").write_text("\n".join(L), encoding="utf-8")
    shutil.rmtree(w, ignore_errors=True)


main()
