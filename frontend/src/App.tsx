import { useState } from "react";
import { detectLang, t, type Key, type Lang } from "./i18n";
import "./styles.css";

const nav: Key[] = ["home", "recent", "tasks", "history"];
const tools: Key[] = ["create", "open", "extract", "repair"];

export default function App() {
  const [lang, setLang] = useState<Lang>(detectLang(navigator.language));
  return (
    <div className="app">
      <aside className="sidebar">
        <h1>{t(lang, "appName")}</h1>
        {nav.map((k) => (<button key={k} className="nav">{t(lang, k)}</button>))}
        <button className="nav lang" onClick={() => setLang(lang === "fr" ? "en" : "fr")}>{lang.toUpperCase()}</button>
      </aside>
      <main>
        <div className="toolbar">
          {tools.map((k) => (<button key={k} className="tool">{t(lang, k)}</button>))}
        </div>
        <p className="drop">{t(lang, "welcome")}</p>
      </main>
    </div>
  );
}
