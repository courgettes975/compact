import { Icon, type IconName } from "./icons";
import { useCallback, useEffect, useMemo, useState } from "react";
import { api, type CreateFormat, type DirListing, type Entry, type Preview, type Profile } from "./api";
import { baseName, formatSize, joinPath, stem } from "./format";
import { detectLang, t, type Key, type Lang } from "./i18n";
import { applyTheme, loadTheme, saveTheme, type ThemePref } from "./theme";
import "./styles.css";

type View = "home" | "archive" | "create" | "tasks" | "history";
type Tone = "ok" | "warn" | "err";
interface Notice { tone: Tone; text: string; lines?: string[] }
interface Job { id: number; op: Key; target: string; ok: boolean; detail: string; at: string }
interface Opened { path: string; format: string; entries: Entry[] }

const FORMATS: CreateFormat[] = ["zip", "7z", "tar", "tar.gz", "tar.xz", "iso"];
const RECENT_KEY = "compact-cli.recent";
const FAV_KEY = "compact-cli.favorites";
const NAV_ICON: Record<string, IconName> = { home: "home", archive: "archive", create: "filePlus", tasks: "list", history: "clock" };
const NAV: { view: View; label: Key }[] = [
  { view: "home", label: "home" },
  { view: "tasks", label: "tasks" },
  { view: "history", label: "history" },
];

function loadRecent(key = RECENT_KEY): string[] {
  try {
    const v = JSON.parse(localStorage.getItem(key) ?? "[]");
    return Array.isArray(v) ? v.filter((x) => typeof x === "string").slice(0, 8) : [];
  } catch {
    return [];
  }
}

export default function App() {
  const [lang, setLang] = useState<Lang>(detectLang(navigator.language));
  const [themePref, setThemePref] = useState<ThemePref>(loadTheme());
  const [view, setView] = useState<View>("home");
  const [opened, setOpened] = useState<Opened | null>(null);
  const [filter, setFilter] = useState("");
  const [inputs, setInputs] = useState<string[]>([]);
  const [format, setFormat] = useState<CreateFormat>("zip");
  const [level, setLevel] = useState<string>(""); // "" = niveau par défaut du format
  const [busy, setBusy] = useState<{ op: Key; target: string } | null>(null);
  const [notice, setNotice] = useState<Notice | null>(null);
  const [jobs, setJobs] = useState<Job[]>([]);
  const [recent, setRecent] = useState<string[]>(loadRecent());
  const [hover, setHover] = useState(false);
  const [splitMib, setSplitMib] = useState("100");
  // Mot de passe : état React uniquement (jamais localStorage, historique ni journal).
  const [password, setPassword] = useState("");
  const [createPw, setCreatePw] = useState("");
  const [prompt, setPrompt] = useState<{ path: string; wrong: boolean } | null>(null);
  const [promptPw, setPromptPw] = useState("");
  const [dual, setDual] = useState(false);
  const [selL, setSelL] = useState<string[]>([]);
  const [selR, setSelR] = useState<string[]>([]);
  const [right, setRight] = useState<DirListing | null>(null);
  const [pv, setPv] = useState<{ name: string; data: Preview } | null>(null);
  const [profiles, setProfiles] = useState<Profile[]>([]);
  const [profile, setProfile] = useState("");
  const [favs, setFavs] = useState<string[]>(loadRecent(FAV_KEY));
  const pw = password || undefined;
  const toggleFav = (p: string) => setFavs((f) => {
    const next = f.includes(p) ? f.filter((x) => x !== p) : [p, ...f].slice(0, 50);
    localStorage.setItem(FAV_KEY, JSON.stringify(next));
    return next;
  });
  useEffect(() => { api.profiles().then(setProfiles).catch(() => setProfiles([])); }, []);
  const selProfile = profiles.find((p) => p.name === profile);
  const effFormat = selProfile?.format ?? format;
  const effLevelRaw = selProfile ? (selProfile.level == null ? "" : String(selProfile.level)) : level;
  const L = (k: Key, v?: Record<string, string | number>) => t(lang, k, v);
  const levelText = (() => {
    if (effFormat === "tar" || effFormat === "iso") return L("levelNone");
    if (effLevelRaw === "") return L("levelTextDefault");
    const n = Number(effLevelRaw);
    return n === 0 ? L("levelText0") : n <= 3 ? L("levelTextLow") : n <= 6 ? L("levelTextMid") : L("levelTextHigh");
  })();

  // Thème : applique et suit le système quand « auto ».
  useEffect(() => {
    const mq = window.matchMedia?.("(prefers-color-scheme: dark)");
    const apply = () => applyTheme(themePref, mq?.matches ?? false);
    apply();
    mq?.addEventListener?.("change", apply);
    return () => mq?.removeEventListener?.("change", apply);
  }, [themePref]);

  /** Message lisible ; les erreurs de mot de passe sont des codes, jamais le secret. */
  const errText = (e: unknown) => {
    const s = String(e);
    if (s.includes("WRONG_PASSWORD")) return t(lang, "pwWrong");
    if (s.includes("PASSWORD_REQUIRED")) return t(lang, "pwRequired");
    return s;
  };

  const record = (op: Key, target: string, ok: boolean, detail: string) =>
    setJobs((j) => [{ id: Date.now() + j.length, op, target, ok, detail, at: new Date().toLocaleTimeString() }, ...j].slice(0, 100));

  /** Exécute une opération du backend : état « en cours », historique, erreurs lisibles. */
  async function run<T>(op: Key, target: string, fn: () => Promise<T>, done: (r: T) => Notice): Promise<T | undefined> {
    setBusy({ op, target });
    setNotice(null);
    try {
      const r = await fn();
      const n = done(r);
      setNotice(n);
      record(op, target, n.tone !== "err", n.text);
      return r;
    } catch (e) {
      if (String(e).includes("CANCELLED")) {
        setNotice({ tone: "warn", text: L("cancelled") });
        record(op, target, false, L("cancelled"));
        return undefined;
      }
      const text = errText(e);
      setNotice({ tone: "err", text: `${L("error")} : ${text}` });
      record(op, target, false, text);
      return undefined;
    } finally {
      setBusy(null);
    }
  }

  const openArchive = useCallback(async (path: string, pwd?: string) => {
    setBusy({ op: "opOpen", target: path });
    setNotice(null);
    try {
      const [format, entries] = await Promise.all([api.detect(path), api.list(path, pwd)]);
      setPassword(pwd ?? "");
      setPrompt(null);
      setPromptPw("");
      setOpened({ path, format, entries });
      setFilter("");
      setView("archive");
      setRecent((r) => {
        const next = [path, ...r.filter((p) => p !== path)].slice(0, 8);
        localStorage.setItem(RECENT_KEY, JSON.stringify(next));
        return next;
      });
    } catch (e) {
      const s = String(e);
      const needPw = s.includes("PASSWORD_REQUIRED") || s.includes("WRONG_PASSWORD");
      const text = s.includes("WRONG_PASSWORD") ? t(lang, "pwWrong") : s.includes("PASSWORD_REQUIRED") ? t(lang, "pwRequired") : s;
      if (needPw) { setPrompt({ path, wrong: s.includes("WRONG_PASSWORD") }); setPromptPw(""); }
      setNotice({ tone: "err", text: `${t(lang, "error")} : ${text}` });
      setJobs((j) => [{ id: Date.now() + j.length, op: "opOpen" as Key, target: path, ok: false, detail: text, at: new Date().toLocaleTimeString() }, ...j]);
    } finally {
      setBusy(null);
    }
  }, [lang]);

  // Lancement avec un fichier (Explorateur) : ouvre l'archive, une seule fois.
  useEffect(() => { api.startupPath().then((p) => { if (p) void openArchive(p); }).catch(() => {}); }, []); // eslint-disable-line react-hooks/exhaustive-deps

  // macOS : "Ouvrir avec" depuis le Finder quand l'application est déjà lancée.
  useEffect(() => {
    let off: (() => void) | undefined;
    let dead = false;
    api.onOpenFile((p) => void openArchive(p)).then((f) => (dead ? f() : (off = f)));
    return () => { dead = true; off?.(); };
  }, [openArchive]);

  // Glisser-déposer natif : ouvre l'archive, ou ajoute des éléments à la création.
  useEffect(() => {
    let off: (() => void) | undefined;
    let dead = false;
    api.onDrop((paths) => {
      if (!paths.length) return;
      if (view === "create") setInputs((i) => [...new Set([...i, ...paths])]);
      else void openArchive(paths[0]);
    }, setHover).then((f) => (dead ? f() : (off = f)));
    return () => { dead = true; off?.(); };
  }, [view, openArchive]);

  const pickAndOpen = async () => {
    const p = await api.pickArchive();
    if (p) await openArchive(p);
  };

  const doExtract = async () => {
    if (!opened) return;
    const folder = await api.pickFolder();
    if (!folder) return;
    const dest = joinPath(folder, stem(opened.path));
    await run("opExtract", opened.path, () => api.extract(opened.path, dest, pw), (r) => ({
      tone: r.rejected.length ? "warn" : "ok",
      text: L("okExtract", { files: r.files }) + ` → ${dest}`,
      lines: r.rejected.length ? [L("rejected"), ...r.rejected.map(([n, why]) => `${n} — ${why}`)] : undefined,
    }));
  };

  const doTest = () => opened && run("opTest", opened.path, () => api.test(opened.path, pw), (r) => ({
    tone: !r.ok ? "err" : r.warning ? "warn" : "ok",
    text: r.ok ? L("okTest", { entries: r.entries }) : L("failTest"),
    lines: [...r.failed.map(([n, e]) => `${n} — ${e}`), ...(r.warning ? [r.warning] : [])],
  }));

  const doDiagnose = () => opened && run("opDiagnose", opened.path, () => api.diagnose(opened.path, pw), (d) => ({
    tone: d.intact ? "ok" : "warn",
    text: `${d.format} : ${d.intact ? L("diagIntact") : L("diagDamaged")} (${d.overall})`,
    lines: [...d.issues, ...(!d.intact && !d.repairable ? [L("diagUnrepairable")] : [])],
  }));

  const doRepair = async () => {
    if (!opened) return;
    const d = await run("opDiagnose", opened.path, () => api.diagnose(opened.path, pw), (x) => ({
      tone: x.intact ? "ok" : "warn",
      text: `${x.format} : ${x.intact ? L("diagIntact") : L("diagDamaged")} (${x.overall})`,
      lines: [...x.issues, ...(!x.intact && !x.repairable ? [L("diagUnrepairable")] : [])],
    }));
    if (!d || d.intact || !d.repairable) return;
    const out = await api.pickSave(`${stem(opened.path)}-repaired.zip`);
    if (!out) return;
    await run("opRepair", opened.path, () => api.repair(opened.path, out, pw), (r) => ({
      tone: r.written > 0 && r.output_verified ? "ok" : "warn",
      text: `${L("repaired", { written: r.written })} — ${r.output_verified ? L("repairedVerified") : L("repairedUnverified")} → ${out}`,
      lines: r.skipped.map(([n, why]) => `${n} — ${why}`),
    }));
  };

  const EXT: Record<string, string> = { Zip: "zip", SevenZ: "7z", Tar: "tar", Gzip: "tar.gz", Xz: "tar.xz" };

  /** Ajout / suppression : reconstruit une NOUVELLE archive (l'originale reste intacte). */
  const doModify = async (add: string[], remove: string[]) => {
    if (!opened) return;
    const out = await api.pickSave(`${stem(opened.path)}-modified.${EXT[opened.format] ?? "zip"}`);
    if (!out) return;
    await run("opModify", opened.path, () => api.modify(opened.path, out, add, remove, pw), (r) => ({
      tone: "ok", text: `${L("okModify", { added: r.added, removed: r.removed })} → ${out}`,
    }));
  };
  const doAddToArchive = async () => {
    const p = await api.pickInputs(false);
    if (p.length) await doModify(p, []);
  };
  const doSplit = async () => {
    if (!opened) return;
    const mib = Number(splitMib);
    if (!Number.isFinite(mib) || mib < 1) return;
    await run("opSplit", opened.path, () => api.split(opened.path, Math.floor(mib)), (r) => ({
      tone: "ok", text: L("okSplit", { n: r.volumes.length }), lines: r.volumes,
    }));
  };

  const addInputs = async (dir: boolean) => {
    const p = await api.pickInputs(dir);
    if (p.length) setInputs((i) => [...new Set([...i, ...p])]);
  };

  const doCreate = async () => {
    if (!inputs.length) return;
    const first = stem(inputs[0]) || "archive";
    const out = await api.pickSave(`${first}.${format}`);
    if (!out) return;
    const eff = selProfile?.format ?? format;
    const noLevel = eff === "tar" || eff === "iso";
    const cpw = !eff.startsWith("tar") && eff !== "iso" && createPw ? createPw : undefined;
    const job = () => (selProfile ? api.createProfile(out, inputs, selProfile.name, cpw) : api.create(out, inputs, format, cpw, noLevel || level === "" ? undefined : Number(level)));
    const r = await run("opCreate", out, job, (x) => ({
      tone: "ok", text: `${L("okCreate", { files: x.files })} → ${out}`,
    }));
    if (r) { setInputs([]); setCreatePw(""); }
  };

  const toggle = (set: (f: (x: string[]) => string[]) => void, n: string) =>
    set((x) => (x.includes(n) ? x.filter((y) => y !== n) : [...x, n]));

  const doPreview = async (name: string) => {
    if (!opened) return;
    const r = await run("opPreview", opened.path, () => api.preview(opened.path, name, pw), () => ({ tone: "ok", text: `${L("preview")} : ${name}` }));
    if (r) setPv({ name, data: r });
  };

  const openDir = async (path: string) => {
    try {
      setRight(await api.listDir(path));
      setSelR([]);
    } catch (e) {
      setNotice({ tone: "err", text: `${L("error")} : ${errText(e)}` });
    }
  };
  const chooseDir = async () => {
    const f = await api.pickFolder();
    if (f) await openDir(f);
  };
  const doCopyRight = async () => {
    if (!opened || !right || !selL.length) return;
    const r = await run("opExtract", opened.path, () => api.extractSelected(opened.path, selL, right.path, pw), (x) => ({
      tone: x.skipped.length || x.rejected.length ? "warn" : "ok",
      text: `${L("okCopied", { n: x.copied })} → ${right.path}`,
      lines: [...x.skipped, ...x.rejected].map(([n, why]) => `${n} — ${why}`),
    }));
    if (r) { setSelL([]); await openDir(right.path); }
  };
  const doAddLeft = async () => {
    if (!right || !selR.length) return;
    await doModify(selR.map((n) => joinPath(right.path, n)), []);
    setSelR([]);
  };

  const doBench = async () => {
    if (!inputs.length) return;
    await run("opBench", inputs[0], () => api.bench(inputs, 3), (r) => ({
      tone: "ok",
      text: L("benchTitle", { bytes: r.input_bytes }),
      lines: r.results.map((x) =>
        `${x.format} ${x.level} — ${formatSize(x.bytes, lang)} (${(x.ratio * 100).toFixed(1)} %) — ${x.median_ms?.toFixed(0) ?? "?"} ms [${x.min_ms?.toFixed(0)}–${x.max_ms?.toFixed(0)}]${x.verified ? "" : " ✗"}${x.error ? " " + x.error : ""}`),
    }));
  };

  const shown = useMemo(() => {
    const q = filter.trim().toLowerCase();
    return (opened?.entries ?? []).filter((e) => !q || e.name.toLowerCase().includes(q)).slice(0, 2000);
  }, [opened, filter]);

  const disabled = busy !== null;

  return (
    <div className={`app${hover ? " hover" : ""}`}>
      <aside className="sidebar">
        <h1>{L("appName")}</h1>
        {NAV.map(({ view: v, label }) => (
          <button key={v} className="nav" aria-current={view === v ? "page" : undefined} onClick={() => setView(v)}>
            <Icon n={NAV_ICON[v]} />{L(label)}
          </button>
        ))}
        <div className="spacer" />
        <label className="pref">{L("theme")}
          <select value={themePref} onChange={(e) => { const v = e.target.value as ThemePref; setThemePref(v); saveTheme(v); }}>
            <option value="auto">{L("themeAuto")}</option>
            <option value="light">{L("themeLight")}</option>
            <option value="dark">{L("themeDark")}</option>
          </select>
        </label>
        <label className="pref">{L("language")}
          <select value={lang} onChange={(e) => setLang(e.target.value as Lang)}>
            <option value="fr">Français</option>
            <option value="en">English</option>
          </select>
        </label>
      </aside>

      <main>
        <div className="toolbar">
          <button className="tool blue" disabled={disabled} onClick={pickAndOpen}><Icon n="folder" />{L("open")}</button>
          <button className="tool green" disabled={disabled} onClick={() => setView("create")}><Icon n="filePlus" />{L("create")}</button>
          <button className="tool orange" disabled={disabled || !opened} onClick={doExtract}><Icon n="download" />{L("extract")}</button>
          <button className="tool purple" disabled={disabled || !opened} onClick={doRepair}><Icon n="wrench" />{L("repair")}</button>
          {busy && <span className="busy" role="status">{L("running")} {L(busy.op)} {baseName(busy.target)}</span>}
          {busy && <button className="tool red" onClick={() => void api.cancel()}><Icon n="cancel" />{L("cancel")}</button>}
        </div>

        {notice && (
          <div className={`notice ${notice.tone}`} role={notice.tone === "err" ? "alert" : "status"}>
            <strong>{notice.text}</strong>
            {notice.lines && notice.lines.length > 0 && (
              <ul>{notice.lines.slice(0, 50).map((l, i) => <li key={i}>{l}</li>)}</ul>
            )}
            <button className="close" onClick={() => setNotice(null)} aria-label={L("close")}>×</button>
          </div>
        )}

        {prompt && (
          <form className="notice warn" onSubmit={(e) => { e.preventDefault(); if (promptPw) void openArchive(prompt.path, promptPw); }}>
            <strong>{prompt.wrong ? L("pwWrong") : L("pwRequired")}</strong>{" "}
            <label className="pref inline">{L("password")}
              <input type="password" autoComplete="off" value={promptPw} onChange={(e) => setPromptPw(e.target.value)} autoFocus />
            </label>
            <button className="tool" type="submit" disabled={disabled || !promptPw}><Icon n="unlock" />{L("unlock")}</button>
            <button className="close" type="button" onClick={() => { setPrompt(null); setPromptPw(""); }} aria-label={L("close")}>×</button>
          </form>
        )}

        {view === "home" && (
          <section>
            <p className="drop">{hover ? L("dropHere") : L("welcome")}</p>
            <h2>{L("recent")}</h2>
            {recent.length === 0 ? <p className="muted">{L("noRecent")}</p> : (
              <ul className="list">
                {recent.map((p) => (
                  <li key={p}>
                    <button className="link" disabled={disabled} onClick={() => openArchive(p)} title={p}>{baseName(p)}</button>{" "}
                    <button className="link" aria-label={`${favs.includes(p) ? L("unfavorite") : L("favorite")} ${baseName(p)}`}
                      onClick={() => toggleFav(p)}>{favs.includes(p) ? "★" : "☆"}</button>
                  </li>
                ))}
              </ul>
            )}
            <h2>{L("favorites")}</h2>
            {favs.length === 0 ? <p className="muted">{L("noFavorites")}</p> : (
              <ul className="list" aria-label={L("favorites")}>
                {favs.map((p) => (
                  <li key={p}><button className="link" disabled={disabled} onClick={() => openArchive(p)} title={p}>{baseName(p)}</button></li>
                ))}
              </ul>
            )}
          </section>
        )}

        {view === "archive" && opened && (
          <section>
            <div className="head">
              <button className="link" onClick={() => setView("home")}>← {L("back")}</button>
              <h2 title={opened.path}>{baseName(opened.path)}</h2>
              <span className="badge">{opened.format}</span>
              <span className="muted">{opened.entries.length} {L("entries")}</span>
            </div>
            <div className="actions">
              <button className="tool" disabled={disabled} onClick={doTest}><Icon n="check" />{L("test")}</button>
              <button className="tool" disabled={disabled} onClick={doDiagnose}><Icon n="search" />{L("diagnose")}</button>
              <button className="tool" disabled={disabled} onClick={doAddToArchive}><Icon n="plus" />{L("addToArchive")}</button>
              <button className="tool" aria-pressed={dual} onClick={() => setDual((d) => !d)}><Icon n="columns" />{L("dualPane")}</button>
              <input type="search" placeholder={L("search")} value={filter} onChange={(e) => setFilter(e.target.value)} />
            </div>
            <div className="actions">
              <button className="tool" disabled={disabled} onClick={doSplit}><Icon n="scissors" />{L("split")}</button>
              <label className="pref inline">{L("volumeSize")}
                <input type="number" min={1} value={splitMib} onChange={(e) => setSplitMib(e.target.value)} style={{ width: 80 }} />
              </label>
            </div>
            <p className="muted small">{L("repairHint")} {L("modifyHint")}</p>
            <div className={dual ? "dual" : undefined}>
            <table>
              <thead><tr><th /><th>{L("name")}</th><th className="num">{L("size")}</th><th /></tr></thead>
              <tbody>
                {shown.map((e) => (
                  <tr key={e.name}>
                    <td><input type="checkbox" aria-label={`${L("select")} ${e.name}`} checked={selL.includes(e.name)} onChange={() => toggle(setSelL, e.name)} /></td>
                    <td>{e.name}</td>
                    <td className="num">{e.is_dir ? "—" : formatSize(e.size, lang)}</td>
                    <td className="num">
                      {!e.is_dir && <button className="link" disabled={disabled} aria-label={`${L("preview")} ${e.name}`}
                        onClick={() => doPreview(e.name)}>{L("preview")}</button>}{" "}
                      <button className="link" disabled={disabled} aria-label={`${L("removeEntry")} ${e.name}`}
                        onClick={() => doModify([], [e.name])}>{L("removeEntry")}</button>
                    </td>
                  </tr>
                ))}
              </tbody>
            </table>
            {dual && (
              <div className="pane" aria-label={L("dualPane")} role="region">
                <div className="actions">
                  <button className="tool" disabled={disabled} onClick={chooseDir}><Icon n="folder" />{L("pickDir")}</button>
                  {right?.parent && <button className="link" onClick={() => openDir(right.parent!)}>{L("parentDir")}</button>}
                </div>
                {!right ? <p className="muted">{L("noDir")}</p> : (
                  <>
                    <p className="muted small" title={right.path}>{right.path}</p>
                    <ul className="list">
                      {right.entries.map((e) => (
                        <li key={e.name}>
                          <input type="checkbox" aria-label={`${L("select")} ${e.name} (${L("dualPane")})`} checked={selR.includes(e.name)} onChange={() => toggle(setSelR, e.name)} />{" "}
                          {e.is_dir
                            ? <button className="link" onClick={() => openDir(joinPath(right.path, e.name))}>{e.name}/</button>
                            : <span>{e.name} <span className="muted">{formatSize(e.size, lang)}</span></span>}
                        </li>
                      ))}
                    </ul>
                    <div className="actions">
                      <button className="tool" disabled={disabled || !selL.length} onClick={doCopyRight}><Icon n="copy" />{L("copyRight")}</button>
                      <button className="tool" disabled={disabled || !selR.length} onClick={doAddLeft}><Icon n="arrowLeft" />{L("addLeft")}</button>
                    </div>
                  </>
                )}
              </div>
            )}
            </div>
            {pv && (
              <div className="preview" role="region" aria-label={L("preview")}>
                <strong>{pv.name}</strong>{" "}
                <button className="close" onClick={() => setPv(null)} aria-label={L("close")}>×</button>
                {pv.data.truncated && <p className="muted small">{L("previewTruncated", { shown: pv.data.shown, size: pv.data.size })}</p>}
                {pv.data.kind === "binary" && <p className="muted small">{L("previewBinary")}</p>}
                <pre>{pv.data.kind === "text" ? pv.data.text : (pv.data.hex ?? []).join("\n")}</pre>
              </div>
            )}
          </section>
        )}

        {view === "create" && (
          <section>
            <h2>{L("create")}</h2>
            <div className="actions">
              <button className="tool" disabled={disabled} onClick={() => addInputs(false)}><Icon n="filePlus" />{L("addFiles")}</button>
              <button className="tool" disabled={disabled} onClick={() => addInputs(true)}><Icon n="folderPlus" />{L("addFolder")}</button>
              <label className="pref inline">{L("profile")}
                <select value={profile} onChange={(e) => setProfile(e.target.value)}>
                  <option value="">{L("profileNone")}</option>
                  {profiles.map((p) => <option key={p.name} value={p.name}>{p.label}</option>)}
                </select>
              </label>
              <label className="pref inline">{L("chooseFormat")}
                <select value={selProfile?.format ?? format} disabled={!!selProfile} onChange={(e) => setFormat(e.target.value as CreateFormat)}>
                  {FORMATS.map((f) => <option key={f} value={f}>{f}</option>)}
                </select>
              </label>
              <label className="pref inline">{L("level")}
                <select value={selProfile ? String(selProfile.level ?? "") : level} disabled={!!selProfile || effFormat === "tar" || effFormat === "iso"}
                  onChange={(e) => setLevel(e.target.value)} aria-describedby="level-help">
                  <option value="">{L("levelDefault")}</option>
                  {[0, 1, 2, 3, 4, 5, 6, 7, 8, 9].map((n) => <option key={n} value={String(n)}>{n}{n === 0 ? ` — ${L("levelStore")}` : n === 1 ? ` — ${L("levelFastest")}` : n === 9 ? ` — ${L("levelSmallest")}` : ""}</option>)}
                </select>
              </label>
              <label className="pref inline">{L("password")}
                <input type="password" autoComplete="off" value={createPw} disabled={(selProfile?.format ?? format).startsWith("tar")}
                  onChange={(e) => setCreatePw(e.target.value)} />
              </label>
            </div>
            <div id="level-help" className="muted small level-help">
              <strong>{L("levelWhat")}</strong> {levelText}
              <ul>
                <li>{L("levelTradeoff")}</li>
                <li>{L("levelMemory")}</li>
                <li>{L("levelIncompressible")}</li>
                <li>{L("levelCompat")}</li>
                <li>{L("levelMeasured")}</li>
              </ul>
            </div>
            <p className="muted small">{L("pwCreateHint")} {selProfile?.encrypt ? L("profileSecureHint") : ""} {L("pwMemory")}</p>
            {inputs.length === 0 ? <p className="drop">{hover ? L("dropHere") : L("noInputs")}</p> : (
              <ul className="list">
                {inputs.map((p) => (
                  <li key={p}>
                    <span title={p}>{baseName(p)}</span>
                    <button className="link" onClick={() => setInputs((i) => i.filter((x) => x !== p))}>{L("remove")}</button>
                  </li>
                ))}
              </ul>
            )}
            <button className="tool green big" disabled={disabled || inputs.length === 0 || (!!selProfile?.encrypt && !createPw)} onClick={doCreate}><Icon n="archive" />{L("createArchive")}</button>{" "}
            <button className="tool" disabled={disabled || inputs.length === 0} onClick={doBench}><Icon n="chart" />{L("compare")}</button>
          </section>
        )}

        {view === "tasks" && (
          <section>
            <h2>{L("tasks")}</h2>
            {busy ? <p role="status">{L("running")} {L(busy.op)} — {baseName(busy.target)}</p> : <p className="muted">{L("noTask")}</p>}
          </section>
        )}

        {view === "history" && (
          <section>
            <h2>{L("history")}</h2>
            {jobs.length === 0 ? <p className="muted">{L("noHistory")}</p> : (
              <ul className="list">
                {jobs.map((j) => (
                  <li key={j.id} className={j.ok ? "ok" : "err"}>
                    <span className="muted">{j.at}</span> <strong>{L(j.op)}</strong> {baseName(j.target)} — {j.detail}
                  </li>
                ))}
              </ul>
            )}
          </section>
        )}
      </main>
    </div>
  );
}
