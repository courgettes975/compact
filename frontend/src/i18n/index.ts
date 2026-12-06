export type Lang = "fr" | "en";

const dict = {
  fr: { appName: "RLE Archive", home: "Accueil", recent: "Archives récentes", tasks: "Tâches", history: "Historique", open: "Ouvrir", create: "Nouvelle archive", extract: "Extraire", repair: "Réparer", welcome: "Glissez une archive ici pour commencer." },
  en: { appName: "RLE Archive", home: "Home", recent: "Recent archives", tasks: "Tasks", history: "History", open: "Open", create: "New archive", extract: "Extract", repair: "Repair", welcome: "Drop an archive here to get started." },
} as const;

export type Key = keyof (typeof dict)["fr"];

export function t(lang: Lang, key: Key): string {
  return dict[lang][key] ?? dict.fr[key];
}

export function detectLang(nav: string | undefined): Lang {
  return nav?.toLowerCase().startsWith("en") ? "en" : "fr";
}
