export type ThemePref = "auto" | "light" | "dark";

/** Thème effectif : « auto » suit le système. */
export function resolveTheme(pref: ThemePref, systemDark: boolean): "light" | "dark" {
  return pref === "auto" ? (systemDark ? "dark" : "light") : pref;
}

export function applyTheme(pref: ThemePref, systemDark: boolean, root: HTMLElement = document.documentElement): void {
  root.dataset.theme = resolveTheme(pref, systemDark);
}

const KEY = "compact-cli.theme";

export function loadTheme(store: Pick<Storage, "getItem"> = localStorage): ThemePref {
  const v = store.getItem(KEY);
  return v === "light" || v === "dark" || v === "auto" ? v : "auto";
}

export function saveTheme(pref: ThemePref, store: Pick<Storage, "setItem"> = localStorage): void {
  store.setItem(KEY, pref);
}
