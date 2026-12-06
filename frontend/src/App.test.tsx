import { render, screen, waitFor, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { beforeEach, describe, expect, it, vi } from "vitest";

// Le backend est entièrement simulé : ces tests valident l'interface, pas le moteur.
let dropCb: ((p: string[]) => void) | undefined;
vi.mock("./api", () => ({
  api: {
    detect: vi.fn(), list: vi.fn(), test: vi.fn(), diagnose: vi.fn(), extract: vi.fn(),
    create: vi.fn(), repair: vi.fn(), startupPath: vi.fn(), preview: vi.fn(), extractSelected: vi.fn(), listDir: vi.fn(), profiles: vi.fn(), createProfile: vi.fn(), bench: vi.fn(), pickArchive: vi.fn(), pickFolder: vi.fn(), onOpenFile: vi.fn(), cancel: vi.fn(),
    pickInputs: vi.fn(), pickSave: vi.fn(), modify: vi.fn(), split: vi.fn(),
    onDrop: vi.fn(async (cb: (p: string[]) => void) => { dropCb = cb; return () => {}; }),
  },
}));
import { api } from "./api";
import App from "./App";

const m = vi.mocked(api, true);
const ENTRIES = [
  { name: "a.txt", size: 2048, is_dir: false },
  { name: "dossier/", size: 0, is_dir: true },
  { name: "dossier/b.bin", size: 5 * 1024 * 1024, is_dir: false },
];

function openedApp() {
  m.pickArchive.mockResolvedValue("C:\\data\\projet.zip");
  m.detect.mockResolvedValue("Zip");
  m.list.mockResolvedValue(ENTRIES);
}
async function openArchive(u: ReturnType<typeof userEvent.setup>) {
  await u.click(screen.getByRole("button", { name: "Ouvrir" }));
  await screen.findByText("projet.zip");
}

beforeEach(() => {
  vi.clearAllMocks();
  dropCb = undefined;
  vi.spyOn(navigator, "language", "get").mockReturnValue("fr-FR");
  m.startupPath.mockResolvedValue(null);
  m.profiles.mockResolvedValue([
    { name: "universal", label: "Partage universel", format: "zip", level: 6, smart: true, encrypt: false },
    { name: "secure", label: "Archive sécurisée", format: "7z", level: 6, smart: false, encrypt: true },
  ]);
  m.onOpenFile.mockResolvedValue(() => {});
  m.onDrop.mockImplementation(async (cb) => { dropCb = cb; return () => {}; });
  Object.defineProperty(window, "matchMedia", {
    configurable: true,
    value: (q: string) => ({ matches: false, media: q, addEventListener() {}, removeEventListener() {} }),
  });
});

describe("App", () => {
  it("accueil en français puis bascule en anglais", async () => {
    const u = userEvent.setup();
    render(<App />);
    expect(screen.getByText("Glissez une archive ici pour commencer.")).toBeInTheDocument();
    await u.selectOptions(screen.getByLabelText("Langue"), "en");
    expect(screen.getByText("Drop an archive here to get started.")).toBeInTheDocument();
  });

  it("thème : choix appliqué sur la racine et mémorisé", async () => {
    const u = userEvent.setup();
    render(<App />);
    expect(document.documentElement.dataset.theme).toBe("light");
    await u.selectOptions(screen.getByLabelText("Thème"), "dark");
    expect(document.documentElement.dataset.theme).toBe("dark");
    expect(localStorage.getItem("compact-cli.theme")).toBe("dark");
  });

  it("ouvre une archive : liste, tailles lisibles, filtre", async () => {
    openedApp();
    const u = userEvent.setup();
    render(<App />);
    await openArchive(u);
    expect(screen.getByText("Zip")).toBeInTheDocument();
    expect(screen.getByText("5.0 Mio")).toBeInTheDocument();
    expect(screen.getByText("2.0 Kio")).toBeInTheDocument();
    await u.type(screen.getByPlaceholderText("Filtrer les fichiers…"), "b.bin");
    expect(screen.queryByText("a.txt")).not.toBeInTheDocument();
    expect(screen.getByText("dossier/b.bin")).toBeInTheDocument();
  });

  it("le glisser-déposer ouvre l'archive", async () => {
    openedApp();
    render(<App />);
    await waitFor(() => expect(dropCb).toBeDefined());
    dropCb!(["C:\\data\\projet.zip"]);
    await screen.findByText("projet.zip");
    expect(m.list).toHaveBeenCalledWith("C:\\data\\projet.zip", undefined);
  });

  it("erreur à l'ouverture : message visible, on reste sur l'accueil", async () => {
    m.pickArchive.mockResolvedValue("C:\\x\\mauvais.zip");
    m.detect.mockRejectedValue("format d'archive inconnu");
    m.list.mockRejectedValue("format d'archive inconnu");
    const u = userEvent.setup();
    render(<App />);
    await u.click(screen.getByRole("button", { name: "Ouvrir" }));
    expect(await screen.findByRole("alert")).toHaveTextContent("format d'archive inconnu");
    expect(screen.getByText("Glissez une archive ici pour commencer.")).toBeInTheDocument();
  });

  it("extraction : dossier choisi + nom de l'archive, refus signalés en avertissement", async () => {
    openedApp();
    m.pickFolder.mockResolvedValue("C:\\out");
    m.extract.mockResolvedValue({ files: 2, bytes: 10, rejected: [["../evil.txt", "chemin refusé"]] });
    const u = userEvent.setup();
    render(<App />);
    await openArchive(u);
    await u.click(screen.getByRole("button", { name: "Extraire" }));
    await waitFor(() => expect(m.extract).toHaveBeenCalledWith("C:\\data\\projet.zip", "C:\\out\\projet", undefined));
    expect(await screen.findByText(/\.\.\/evil\.txt — chemin refusé/)).toBeInTheDocument();
    expect(screen.getByText("Entrées refusées par la sécurité")).toBeInTheDocument();
  });

  it("annulation : bouton Annuler pendant l'opération, message neutre sans erreur", async () => {
    openedApp();
    m.pickFolder.mockResolvedValue("C:\out");
    let reject!: (e: unknown) => void;
    m.extract.mockReturnValue(new Promise((_, rj) => { reject = rj; }));
    m.cancel.mockResolvedValue(true);
    const u = userEvent.setup();
    render(<App />);
    await openArchive(u);
    expect(screen.queryByRole("button", { name: "Annuler" })).not.toBeInTheDocument();
    await u.click(screen.getByRole("button", { name: "Extraire" }));
    await u.click(await screen.findByRole("button", { name: "Annuler" }));
    expect(m.cancel).toHaveBeenCalledTimes(1);
    reject("CANCELLED");
    expect(await screen.findByText(/Opération annulée/)).toBeInTheDocument();
    expect(screen.queryByText(/CANCELLED/)).not.toBeInTheDocument();
    await waitFor(() => expect(screen.queryByRole("button", { name: "Annuler" })).not.toBeInTheDocument());
  });

  it("test d'un TAR brut : réussite mais avertissement (aucune somme de contrôle)", async () => {
    openedApp();
    m.test.mockResolvedValue({ ok: true, entries: 3, failed: [], warning: "TAR brut : aucune somme de contrôle des données" });
    const u = userEvent.setup();
    render(<App />);
    await openArchive(u);
    await u.click(screen.getByRole("button", { name: "Tester" }));
    expect(await screen.findByText("TAR brut : aucune somme de contrôle des données")).toBeInTheDocument();
  });

  it("test d'intégrité en échec : alerte avec le détail", async () => {
    openedApp();
    m.test.mockResolvedValue({ ok: false, entries: 3, failed: [["a.txt", "CRC invalide"]] });
    const u = userEvent.setup();
    render(<App />);
    await openArchive(u);
    await u.click(screen.getByRole("button", { name: "Tester" }));
    expect(await screen.findByText("Défauts détectés")).toBeInTheDocument();
    expect(screen.getByText("a.txt — CRC invalide")).toBeInTheDocument();
  });

  it("réparation : diagnostic d'abord, nouvelle archive, état « vérifiée » affiché", async () => {
    openedApp();
    m.diagnose.mockResolvedValue({ format: "Zip", overall: "PartiallyRecovered", intact: false, repairable: true, issues: ["répertoire central absent"] });
    m.pickSave.mockResolvedValue("C:\\data\\projet-repaired.zip");
    m.repair.mockResolvedValue({ overall: "PartiallyRecovered", written: 2, output_verified: true, skipped: [["c.txt", "CRC invalide"]] });
    const u = userEvent.setup();
    render(<App />);
    await openArchive(u);
    await u.click(screen.getByRole("button", { name: "Réparer" }));
    await waitFor(() => expect(m.repair).toHaveBeenCalledWith("C:\\data\\projet.zip", "C:\\data\\projet-repaired.zip", undefined));
    expect(m.pickSave).toHaveBeenCalledWith("projet-repaired.zip");
    expect(await screen.findByText(/2 fichier\(s\) récupéré\(s\) — archive de sortie vérifiée/)).toBeInTheDocument();
  });

  it("réparation : archive intacte ou non réparable → aucune écriture", async () => {
    openedApp();
    m.diagnose.mockResolvedValue({ format: "SevenZ", overall: "Corrupted", intact: false, repairable: false, issues: ["CRC d'en-tête invalide"] });
    const u = userEvent.setup();
    render(<App />);
    await openArchive(u);
    await u.click(screen.getByRole("button", { name: "Réparer" }));
    expect(await screen.findByText("Aucune réparation disponible pour ce format.")).toBeInTheDocument();
    expect(m.pickSave).not.toHaveBeenCalled();
    expect(m.repair).not.toHaveBeenCalled();
  });

  it("création : éléments ajoutés, format choisi, historique renseigné", async () => {
    m.pickInputs.mockResolvedValueOnce(["C:\\docs\\a.txt"]).mockResolvedValueOnce(["C:\\docs\\dossier"]);
    m.pickSave.mockResolvedValue("C:\\out\\a.tar.gz");
    m.create.mockResolvedValue({ files: 2, out: "C:\\out\\a.tar.gz" });
    const u = userEvent.setup();
    render(<App />);
    await u.click(screen.getByRole("button", { name: "Nouvelle archive" }));
    expect(screen.getByRole("button", { name: "Créer l'archive" })).toBeDisabled();
    await u.click(screen.getByRole("button", { name: "Ajouter des fichiers" }));
    await u.click(screen.getByRole("button", { name: "Ajouter un dossier" }));
    expect(m.pickInputs).toHaveBeenNthCalledWith(2, true);
    await u.selectOptions(screen.getByLabelText("Format de l'archive"), "tar.gz");
    await u.click(screen.getByRole("button", { name: "Créer l'archive" }));
    await waitFor(() => expect(m.create).toHaveBeenCalledWith("C:\\out\\a.tar.gz", ["C:\\docs\\a.txt", "C:\\docs\\dossier"], "tar.gz", undefined, undefined));
    await u.click(screen.getByRole("button", { name: "Historique" }));
    const item = (await screen.findByText("Création")).closest("li")!;
    expect(within(item).getByText(/2 fichier\(s\) archivé\(s\)/)).toBeInTheDocument();
  });

  it("niveau de compression : choix transmis, texte explicatif adapté, désactivé pour tar/iso", async () => {
    m.pickInputs.mockResolvedValue(["C:\docs\a.txt"]);
    m.pickSave.mockResolvedValue("C:\out\a.zip");
    m.create.mockResolvedValue({ files: 1, out: "C:\out\a.zip" });
    const u = userEvent.setup();
    render(<App />);
    await u.click(screen.getByRole("button", { name: "Nouvelle archive" }));
    expect(screen.getByText(/niveau par défaut du format est utilisé/i)).toBeInTheDocument();
    const lvl = screen.getByLabelText("Niveau de compression");
    await u.selectOptions(lvl, "9");
    expect(screen.getByText(/7 à 9 : fichiers les plus petits/)).toBeInTheDocument();
    await u.selectOptions(lvl, "0");
    expect(screen.getByText(/0 : zip et tar\.gz stockent/)).toBeInTheDocument();
    expect(screen.getByText(/ne fait alors que perdre du temps|déjà zippés/)).toBeInTheDocument();
    await u.selectOptions(lvl, "9");
    await u.click(screen.getByRole("button", { name: "Ajouter des fichiers" }));
    await u.click(screen.getByRole("button", { name: "Créer l'archive" }));
    await waitFor(() => expect(m.create).toHaveBeenCalledWith("C:\out\a.zip", ["C:\docs\a.txt"], "zip", undefined, 9));
    await u.selectOptions(screen.getByLabelText("Format de l'archive"), "iso");
    expect(lvl).toBeDisabled();
    expect(screen.getByText(/ne compresse pas : le niveau n'a aucun effet/)).toBeInTheDocument();
  });

  it("création annulée dans la boîte d'enregistrement : rien n'est créé", async () => {
    m.pickInputs.mockResolvedValue(["C:\\docs\\a.txt"]);
    m.pickSave.mockResolvedValue(null);
    const u = userEvent.setup();
    render(<App />);
    await u.click(screen.getByRole("button", { name: "Nouvelle archive" }));
    await u.click(screen.getByRole("button", { name: "Ajouter des fichiers" }));
    await u.click(screen.getByRole("button", { name: "Créer l'archive" }));
    expect(m.create).not.toHaveBeenCalled();
  });

  it("suppression d'une entrée : nouvelle archive du même format, jamais l'originale", async () => {
    openedApp();
    m.pickSave.mockResolvedValue("C:\\data\\projet-modified.zip");
    m.modify.mockResolvedValue({ format: "zip", added: 0, removed: 1, verified: true });
    const u = userEvent.setup();
    render(<App />);
    await openArchive(u);
    await u.click(screen.getByRole("button", { name: "Supprimer a.txt" }));
    await waitFor(() => expect(m.modify).toHaveBeenCalledWith("C:\\data\\projet.zip", "C:\\data\\projet-modified.zip", [], ["a.txt"], undefined));
    expect(m.pickSave).toHaveBeenCalledWith("projet-modified.zip");
    expect(await screen.findByText(/0 ajouté\(s\), 1 supprimé\(s\)/)).toBeInTheDocument();
  });

  it("ajout : fichiers choisis puis nouvelle archive ; annulation = aucun appel", async () => {
    openedApp();
    m.pickInputs.mockResolvedValue(["C:\\x\\n.txt"]);
    m.pickSave.mockResolvedValueOnce(null).mockResolvedValueOnce("C:\\data\\projet-modified.zip");
    m.modify.mockResolvedValue({ format: "zip", added: 1, removed: 0, verified: true });
    const u = userEvent.setup();
    render(<App />);
    await openArchive(u);
    await u.click(screen.getByRole("button", { name: "Ajouter à l'archive" }));
    expect(m.modify).not.toHaveBeenCalled();
    await u.click(screen.getByRole("button", { name: "Ajouter à l'archive" }));
    await waitFor(() => expect(m.modify).toHaveBeenCalledWith("C:\\data\\projet.zip", "C:\\data\\projet-modified.zip", ["C:\\x\\n.txt"], [], undefined));
  });

  it("découpage en volumes : taille en Mio transmise", async () => {
    openedApp();
    m.split.mockResolvedValue({ volumes: ["C:\\data\\projet.zip.001", "C:\\data\\projet.zip.002"] });
    const u = userEvent.setup();
    render(<App />);
    await openArchive(u);
    const n = screen.getByLabelText("Mio par volume");
    await u.clear(n);
    await u.type(n, "50");
    await u.click(screen.getByRole("button", { name: "Découper" }));
    await waitFor(() => expect(m.split).toHaveBeenCalledWith("C:\\data\\projet.zip", 50));
    expect(await screen.findByText("2 volume(s) créé(s)")).toBeInTheDocument();
  });

  it("boutons d'action bloqués pendant une opération", async () => {
    openedApp();
    let release!: () => void;
    m.test.mockReturnValue(new Promise((r) => { release = () => r({ ok: true, entries: 3, failed: [] }); }));
    const u = userEvent.setup();
    render(<App />);
    await openArchive(u);
    await u.click(screen.getByRole("button", { name: "Tester" }));
    expect(screen.getByRole("button", { name: "Extraire" })).toBeDisabled();
    expect(screen.getByRole("status")).toHaveTextContent("En cours…");
    release();
    expect(await screen.findByText("Archive saine (3 éléments)")).toBeInTheDocument();
    expect(screen.getByRole("button", { name: "Extraire" })).toBeEnabled();
  });

  it("archive chiffrée : demande du mot de passe, puis ouverture et opérations avec ce mot de passe", async () => {
    m.pickArchive.mockResolvedValue("C:\\data\\secret.7z");
    m.detect.mockResolvedValue("SevenZ");
    m.list.mockRejectedValueOnce("PASSWORD_REQUIRED").mockRejectedValueOnce("WRONG_PASSWORD").mockResolvedValue(ENTRIES);
    m.test.mockResolvedValue({ ok: true, entries: 3, failed: [] });
    const u = userEvent.setup();
    render(<App />);
    await u.click(screen.getByRole("button", { name: "Ouvrir" }));
    expect(await screen.findByText("Cette archive est chiffrée : mot de passe requis.", { selector: "strong" })).toBeInTheDocument();
    await u.type(screen.getByLabelText("Mot de passe"), "faux");
    await u.click(screen.getByRole("button", { name: "Déverrouiller" }));
    expect(await screen.findByText("Mot de passe incorrect (ou données chiffrées corrompues).", { selector: "strong" })).toBeInTheDocument();
    await u.clear(screen.getByLabelText("Mot de passe"));
    await u.type(screen.getByLabelText("Mot de passe"), "Secret#123");
    await u.click(screen.getByRole("button", { name: "Déverrouiller" }));
    await screen.findByText("secret.7z");
    expect(m.list).toHaveBeenLastCalledWith("C:\\data\\secret.7z", "Secret#123");
    await u.click(screen.getByRole("button", { name: "Tester" }));
    await waitFor(() => expect(m.test).toHaveBeenCalledWith("C:\\data\\secret.7z", "Secret#123"));
  });

  it("le mot de passe n'est ni mémorisé ni écrit dans l'historique", async () => {
    m.pickArchive.mockResolvedValue("C:\\data\\secret.7z");
    m.detect.mockResolvedValue("SevenZ");
    m.list.mockRejectedValueOnce("PASSWORD_REQUIRED").mockRejectedValueOnce("WRONG_PASSWORD");
    const u = userEvent.setup();
    const { container } = render(<App />);
    await u.click(screen.getByRole("button", { name: "Ouvrir" }));
    await screen.findByLabelText("Mot de passe");
    await u.type(screen.getByLabelText("Mot de passe"), "TopSecret42");
    await u.click(screen.getByRole("button", { name: "Déverrouiller" }));
    await screen.findByText("Mot de passe incorrect (ou données chiffrées corrompues).", { selector: "strong" });
    await u.click(screen.getByRole("button", { name: "Historique" }));
    expect(container.textContent).not.toContain("TopSecret42");
    expect(JSON.stringify({ ...localStorage })).not.toContain("TopSecret42");
    expect(JSON.stringify({ ...sessionStorage })).not.toContain("TopSecret42");
    expect(screen.getByLabelText("Mot de passe")).toHaveAttribute("type", "password");
  });

  it("création chiffrée : mot de passe transmis pour zip/7z, ignoré et désactivé pour tar", async () => {
    m.pickInputs.mockResolvedValue(["C:\\docs\\a.txt"]);
    m.pickSave.mockResolvedValue("C:\\out\\a.7z");
    m.create.mockResolvedValue({ files: 1, out: "C:\\out\\a.7z" });
    const u = userEvent.setup();
    render(<App />);
    await u.click(screen.getByRole("button", { name: "Nouvelle archive" }));
    await u.click(screen.getByRole("button", { name: "Ajouter des fichiers" }));
    await u.selectOptions(screen.getByLabelText("Format de l'archive"), "7z");
    await u.type(screen.getByLabelText("Mot de passe"), "Secret#123");
    await u.click(screen.getByRole("button", { name: "Créer l'archive" }));
    await waitFor(() => expect(m.create).toHaveBeenCalledWith("C:\\out\\a.7z", ["C:\\docs\\a.txt"], "7z", "Secret#123", undefined));
    await u.selectOptions(screen.getByLabelText("Format de l'archive"), "tar.gz");
    expect(screen.getByLabelText("Mot de passe")).toBeDisabled();
  });

  it("profil : format imposé par le profil ; profil sécurisé exige un mot de passe", async () => {
    m.pickInputs.mockResolvedValue(["C:\docs\a.txt"]);
    m.pickSave.mockResolvedValue("C:\out\a.7z");
    m.createProfile.mockResolvedValue({ files: 1, out: "C:\out\a.7z" });
    const u = userEvent.setup();
    render(<App />);
    await u.click(screen.getByRole("button", { name: "Nouvelle archive" }));
    await u.click(screen.getByRole("button", { name: "Ajouter des fichiers" }));
    await u.selectOptions(await screen.findByLabelText("Profil"), "secure");
    expect(screen.getByLabelText("Format de l'archive")).toBeDisabled();
    expect(screen.getByLabelText("Format de l'archive")).toHaveValue("7z");
    expect(screen.getByRole("button", { name: "Créer l'archive" })).toBeDisabled();
    await u.type(screen.getByLabelText("Mot de passe"), "Secret#123");
    await u.click(screen.getByRole("button", { name: "Créer l'archive" }));
    await waitFor(() => expect(m.createProfile).toHaveBeenCalledWith("C:\out\a.7z", ["C:\docs\a.txt"], "secure", "Secret#123"));
    expect(m.create).not.toHaveBeenCalled();
  });

  it("comparaison des algorithmes : résultats affichés, vérifiés", async () => {
    m.pickInputs.mockResolvedValue(["C:\docs\a.txt"]);
    m.bench.mockResolvedValue({ input_bytes: 1000, runs: 3, os: "windows", cpus: 8, note: "", results: [
      { format: "zip", level: 6, bytes: 400, ratio: 0.4, median_ms: 12, min_ms: 11, max_ms: 14, verified: true, runs: 3, error: null },
      { format: "7z", level: 6, bytes: 300, ratio: 0.3, median_ms: 40, min_ms: 39, max_ms: 45, verified: true, runs: 3, error: null },
    ] });
    const u = userEvent.setup();
    render(<App />);
    await u.click(screen.getByRole("button", { name: "Nouvelle archive" }));
    expect(screen.getByRole("button", { name: "Comparer les algorithmes" })).toBeDisabled();
    await u.click(screen.getByRole("button", { name: "Ajouter des fichiers" }));
    await u.click(screen.getByRole("button", { name: "Comparer les algorithmes" }));
    expect(await screen.findByText(/Comparaison sur 1000 octets/)).toBeInTheDocument();
    expect(screen.getByText(/7z 6 — .*30\.0 %.*40 ms/)).toBeInTheDocument();
    expect(m.bench).toHaveBeenCalledWith(["C:\docs\a.txt"], 3);
  });

  it("favoris : ajout depuis les récents, mémorisé, retrait possible", async () => {
    localStorage.setItem("compact-cli.recent", JSON.stringify(["C:\\data\\projet.zip"]));
    const u = userEvent.setup();
    render(<App />);
    await u.click(screen.getByRole("button", { name: "Favori projet.zip" }));
    expect(JSON.parse(localStorage.getItem("compact-cli.favorites")!)).toEqual(["C:\\data\\projet.zip"]);
    expect(within(screen.getByLabelText("Favoris")).getByText("projet.zip")).toBeInTheDocument();
    await u.click(screen.getByRole("button", { name: "Retirer des favoris projet.zip" }));
    expect(JSON.parse(localStorage.getItem("compact-cli.favorites")!)).toEqual([]);
  });

  it("aperçu : texte affiché, tronqué signalé, binaire en hexadécimal", async () => {
    openedApp();
    m.preview.mockResolvedValueOnce({ kind: "text", text: "bonjour", size: 7, shown: 7, truncated: false })
      .mockResolvedValueOnce({ kind: "binary", hex: ["00000000  00 01 02"], size: 5242880, shown: 16, truncated: true });
    const u = userEvent.setup();
    render(<App />);
    await openArchive(u);
    await u.click(screen.getByRole("button", { name: "Aperçu a.txt" }));
    expect(await screen.findByText("bonjour")).toBeInTheDocument();
    expect(m.preview).toHaveBeenCalledWith("C:\\data\\projet.zip", "a.txt", undefined);
    expect(screen.queryByRole("button", { name: "Aperçu dossier/" })).toBeNull();
    await u.click(screen.getByRole("button", { name: "Aperçu dossier/b.bin" }));
    expect(await screen.findByText("Fichier binaire (hexadécimal)")).toBeInTheDocument();
    expect(screen.getByText(/Aperçu tronqué \(16 sur 5242880 octets\)/)).toBeInTheDocument();
  });

  it("double panneau : copie de la sélection vers le dossier de droite, ajout depuis la droite", async () => {
    openedApp();
    m.pickFolder.mockResolvedValue("C:\\out");
    m.listDir.mockResolvedValue({ path: "C:\\out", parent: "C:\\", entries: [{ name: "n.txt", is_dir: false, size: 3 }] });
    m.extractSelected.mockResolvedValue({ copied: 1, skipped: [], rejected: [] });
    m.pickSave.mockResolvedValue("C:\\data\\projet-modified.zip");
    m.modify.mockResolvedValue({ format: "zip", added: 1, removed: 0, verified: true });
    const u = userEvent.setup();
    render(<App />);
    await openArchive(u);
    await u.click(screen.getByRole("button", { name: "Double panneau" }));
    await u.click(screen.getByRole("button", { name: "Choisir un dossier…" }));
    await screen.findByText("C:\\out");
    expect(screen.getByRole("button", { name: "Copier la sélection → ici" })).toBeDisabled();
    await u.click(screen.getByRole("checkbox", { name: "Sélectionner a.txt" }));
    await u.click(screen.getByRole("button", { name: "Copier la sélection → ici" }));
    await waitFor(() => expect(m.extractSelected).toHaveBeenCalledWith("C:\\data\\projet.zip", ["a.txt"], "C:\\out", undefined));
    expect(await screen.findByText(/1 fichier\(s\) copié\(s\)/)).toBeInTheDocument();
    await u.click(screen.getByRole("checkbox", { name: "Sélectionner n.txt (Double panneau)" }));
    await u.click(screen.getByRole("button", { name: "← Ajouter la sélection à l'archive" }));
    await waitFor(() => expect(m.modify).toHaveBeenCalledWith("C:\\data\\projet.zip", "C:\\data\\projet-modified.zip", ["C:\\out\\n.txt"], [], undefined));
  });

  it("lancement par l'Explorateur : l'archive passée en argument s'ouvre", async () => {
    m.startupPath.mockResolvedValue("C:\\data\\projet.zip");
    m.detect.mockResolvedValue("Zip");
    m.list.mockResolvedValue(ENTRIES);
    render(<App />);
    expect(await screen.findByText("projet.zip")).toBeInTheDocument();
    expect(m.list).toHaveBeenCalledWith("C:\\data\\projet.zip", undefined);
  });
});
