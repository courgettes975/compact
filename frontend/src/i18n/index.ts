export type Lang = "fr" | "en";

const dict = {
  fr: {
    appName: "RLE Archive", home: "Accueil", recent: "Archives récentes", tasks: "Tâches", history: "Historique",
    open: "Ouvrir", create: "Nouvelle archive", extract: "Extraire", repair: "Réparer",
    welcome: "Glissez une archive ici pour commencer.", dropHere: "Déposez pour ajouter",
    noRecent: "Aucune archive récente.", noHistory: "Aucune opération pour l'instant.", noTask: "Aucune tâche en cours.",
    test: "Tester", diagnose: "Diagnostiquer", back: "Retour", search: "Filtrer les fichiers…",
    name: "Nom", size: "Taille", entries: "éléments", format: "Format", running: "En cours…", cancel: "Annuler", cancelled: "Opération annulée : aucune sortie partielle conservée.",
    theme: "Thème", themeAuto: "Auto", themeLight: "Clair", themeDark: "Sombre", language: "Langue",
    addFiles: "Ajouter des fichiers", addFolder: "Ajouter un dossier", noInputs: "Aucun élément sélectionné.",
    remove: "Retirer", createArchive: "Créer l'archive", chooseFormat: "Format de l'archive",
    opOpen: "Ouverture", opExtract: "Extraction", opTest: "Test", opDiagnose: "Diagnostic", opRepair: "Réparation", opCreate: "Création",
    okExtract: "{files} fichier(s) extrait(s)", okCreate: "{files} fichier(s) archivé(s)",
    okTest: "Archive saine ({entries} éléments)", failTest: "Défauts détectés",
    diagIntact: "Archive intacte", diagDamaged: "Archive endommagée", diagUnrepairable: "Aucune réparation disponible pour ce format.",
    repairHint: "La réparation crée une NOUVELLE archive ; l'original n'est jamais modifié.",
    rejected: "Entrées refusées par la sécurité", repaired: "Réparation : {written} fichier(s) récupéré(s)",
    repairedVerified: "archive de sortie vérifiée", repairedUnverified: "archive de sortie NON vérifiée",
    error: "Erreur", close: "Fermer", unsupported: "Format non pris en charge",
    addToArchive: "Ajouter à l'archive", removeEntry: "Supprimer", split: "Découper", volumeSize: "Mio par volume",
    opModify: "Modification", opSplit: "Découpage",
    okModify: "{added} ajouté(s), {removed} supprimé(s) → nouvelle archive vérifiée", okSplit: "{n} volume(s) créé(s)",
    modifyHint: "Une NOUVELLE archive est créée ; l'originale reste intacte.",
    password: "Mot de passe", pwRequired: "Cette archive est chiffrée : mot de passe requis.",
    pwWrong: "Mot de passe incorrect (ou données chiffrées corrompues).", unlock: "Déverrouiller",
    pwCreateHint: "Chiffrement AES-256 (zip, 7z). Non disponible pour les formats tar.",
    profile: "Profil", profileNone: "Aucun (format manuel)", profileSecureHint: "Ce profil exige un mot de passe.",
    compare: "Comparer les algorithmes", opBench: "Comparaison", benchTitle: "Comparaison sur {bytes} octets (durées propres à cette machine)",
    favorite: "Favori", unfavorite: "Retirer des favoris", favorites: "Favoris", noFavorites: "Aucun favori.",
    preview: "Aperçu", opPreview: "Aperçu", dualPane: "Double panneau", pickDir: "Choisir un dossier…", parentDir: "Dossier parent",
    copyRight: "Copier la sélection → ici", addLeft: "← Ajouter la sélection à l'archive", select: "Sélectionner", noDir: "Aucun dossier choisi.",
    okCopied: "{n} fichier(s) copié(s)", previewTruncated: "Aperçu tronqué ({shown} sur {size} octets)", previewBinary: "Fichier binaire (hexadécimal)",
    pwMemory: "Le mot de passe reste en mémoire le temps de la session et n'est jamais enregistré.",
  },
  en: {
    appName: "RLE Archive", home: "Home", recent: "Recent archives", tasks: "Tasks", history: "History",
    open: "Open", create: "New archive", extract: "Extract", repair: "Repair",
    welcome: "Drop an archive here to get started.", dropHere: "Drop to add",
    noRecent: "No recent archives.", noHistory: "No operations yet.", noTask: "No running task.",
    test: "Test", diagnose: "Diagnose", back: "Back", search: "Filter files…",
    name: "Name", size: "Size", entries: "items", format: "Format", running: "Running…", cancel: "Cancel", cancelled: "Operation cancelled: no partial output kept.",
    theme: "Theme", themeAuto: "Auto", themeLight: "Light", themeDark: "Dark", language: "Language",
    addFiles: "Add files", addFolder: "Add folder", noInputs: "Nothing selected.",
    remove: "Remove", createArchive: "Create archive", chooseFormat: "Archive format",
    opOpen: "Open", opExtract: "Extraction", opTest: "Test", opDiagnose: "Diagnosis", opRepair: "Repair", opCreate: "Creation",
    okExtract: "{files} file(s) extracted", okCreate: "{files} file(s) archived",
    okTest: "Archive is healthy ({entries} items)", failTest: "Defects found",
    diagIntact: "Archive is intact", diagDamaged: "Archive is damaged", diagUnrepairable: "No repair available for this format.",
    repairHint: "Repair creates a NEW archive; the original is never modified.",
    rejected: "Entries refused by security", repaired: "Repair: {written} file(s) recovered",
    repairedVerified: "output archive verified", repairedUnverified: "output archive NOT verified",
    error: "Error", close: "Close", unsupported: "Unsupported format",
    addToArchive: "Add to archive", removeEntry: "Delete", split: "Split", volumeSize: "MiB per volume",
    opModify: "Modification", opSplit: "Splitting",
    okModify: "{added} added, {removed} deleted → new verified archive", okSplit: "{n} volume(s) created",
    modifyHint: "A NEW archive is created; the original stays untouched.",
    password: "Password", pwRequired: "This archive is encrypted: password required.",
    pwWrong: "Wrong password (or corrupted encrypted data).", unlock: "Unlock",
    pwCreateHint: "AES-256 encryption (zip, 7z). Not available for tar formats.",
    profile: "Profile", profileNone: "None (manual format)", profileSecureHint: "This profile requires a password.",
    compare: "Compare algorithms", opBench: "Comparison", benchTitle: "Comparison on {bytes} bytes (timings specific to this machine)",
    favorite: "Favorite", unfavorite: "Remove from favorites", favorites: "Favorites", noFavorites: "No favorites.",
    preview: "Preview", opPreview: "Preview", dualPane: "Dual pane", pickDir: "Choose a folder…", parentDir: "Parent folder",
    copyRight: "Copy selection → here", addLeft: "← Add selection to archive", select: "Select", noDir: "No folder chosen.",
    okCopied: "{n} file(s) copied", previewTruncated: "Preview truncated ({shown} of {size} bytes)", previewBinary: "Binary file (hex)",
    pwMemory: "The password stays in memory for this session only and is never saved.",
  },
} as const;

export type Key = keyof (typeof dict)["fr"];

/** Exposé pour les tests de complétude des traductions. */
export const dictionaries = dict;

/** Traduit une clé ; `{nom}` est remplacé par `vars.nom`. */
export function t(lang: Lang, key: Key, vars?: Record<string, string | number>): string {
  const raw: string = dict[lang][key] ?? dict.fr[key];
  return vars ? raw.replace(/\{(\w+)\}/g, (_, k: string) => String(vars[k] ?? "")) : raw;
}

export function detectLang(nav: string | undefined): Lang {
  return nav?.toLowerCase().startsWith("en") ? "en" : "fr";
}

