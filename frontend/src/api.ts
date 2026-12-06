// Couche unique d'accès au backend Tauri. Les tests mockent ce module.
import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import { getCurrentWebview } from "@tauri-apps/api/webview";
import { open, save } from "@tauri-apps/plugin-dialog";

export interface Entry { name: string; size: number; is_dir?: boolean }
export interface TestResult { ok: boolean; entries: number; failed: [string, string][]; warning?: string }
export interface Diagnosis {
  format: string; overall: string; intact: boolean; repairable: boolean; issues: string[];
}
export interface ExtractResult { files: number; bytes: number; rejected: [string, string][] }
export interface RepairResult { overall: string; written: number; output_verified: boolean; skipped: [string, string][] }
export interface Profile { name: string; label: string; format: string; level: number | null; smart: boolean; encrypt: boolean }
export interface BenchRow { format: string; level: number; bytes: number; ratio: number; median_ms: number | null; min_ms: number | null; max_ms: number | null; verified: boolean; runs: number; error: string | null }
export interface BenchResult { input_bytes: number; runs: number; os: string; cpus: number; note: string; results: BenchRow[] }
export interface Preview { kind: "text" | "binary"; text?: string; hex?: string[]; size: number; shown: number; truncated: boolean }
export interface DirListing { path: string; parent: string | null; entries: { name: string; is_dir: boolean; size: number }[] }
export interface SelectedResult { copied: number; skipped: [string, string][]; rejected: [string, string][] }
export type CreateFormat = "zip" | "7z" | "tar" | "tar.gz" | "tar.xz" | "iso";

export const api = {
  detect: (path: string) => invoke<string>("detect_format", { path }),
  // `password` : en mémoire seulement, transmis au backend pour l'opération, jamais stocké ni journalisé.
  // Erreurs de mot de passe : chaînes stables "PASSWORD_REQUIRED" / "WRONG_PASSWORD".
  list: (path: string, password?: string) => invoke<Entry[]>("list_archive", { path, password }),
  test: (path: string, password?: string) => invoke<TestResult>("test_archive", { path, password }),
  diagnose: (path: string, password?: string) => invoke<Diagnosis>("diagnose_archive", { path, password }),
  extract: (path: string, dest: string, password?: string) =>
    invoke<ExtractResult>("extract_archive", { path, dest, password }),
  create: (out: string, inputs: string[], format: CreateFormat, password?: string, level?: number) =>
    invoke<{ files: number; out: string }>("create_archive", { out, inputs, format, password, level }),
  preview: (path: string, entry: string, password?: string) => invoke<Preview>("preview_entry", { path, entry, password }),
  extractSelected: (path: string, names: string[], dest: string, password?: string) =>
    invoke<SelectedResult>("extract_selected", { path, names, dest, password }),
  listDir: (path: string) => invoke<DirListing>("list_dir", { path }),
  /** Annule l'opération en cours (le moteur supprime les sorties partielles). */
  cancel: () => invoke<boolean>("cancel_operation"),
  startupPath: () => invoke<string | null>("startup_path"),
  profiles: () => invoke<Profile[]>("list_profiles"),
  createProfile: (out: string, inputs: string[], profile: string, password?: string) =>
    invoke<{ files: number; out: string }>("create_profile_archive", { out, inputs, profile, password }),
  bench: (inputs: string[], runs: number) => invoke<BenchResult>("bench_inputs", { inputs, runs }),
  repair: (path: string, out: string, password?: string) =>
    invoke<RepairResult>("repair_archive", { path, out, password }),

  modify: (path: string, out: string, add: string[], remove: string[], password?: string) =>
    invoke<{ format: string; added: number; removed: number; verified: boolean }>("modify_archive", { path, out, add, remove, password }),
  split: (path: string, sizeMib: number) => invoke<{ volumes: string[] }>("split_archive", { path, sizeMib }),

  pickArchive: async (): Promise<string | null> => {
    const r = await open({ multiple: false, directory: false });
    return typeof r === "string" ? r : null;
  },
  pickFolder: async (): Promise<string | null> => {
    const r = await open({ multiple: false, directory: true });
    return typeof r === "string" ? r : null;
  },
  pickInputs: async (directory: boolean): Promise<string[]> => {
    const r = await open({ multiple: true, directory });
    return Array.isArray(r) ? r : typeof r === "string" ? [r] : [];
  },
  pickSave: async (defaultPath: string): Promise<string | null> => save({ defaultPath }),

  /** macOS : fichier ouvert depuis le Finder alors que l'application tourne déjà. */
  onOpenFile: async (cb: (path: string) => void): Promise<() => void> => {
    try {
      return await listen<string>("compact-cli://open-file", (e) => cb(e.payload));
    } catch {
      return () => {}; // hors Tauri (navigateur / tests)
    }
  },

  /** Abonne le glisser-déposer natif ; renvoie la fonction de désabonnement. */
  onDrop: async (cb: (paths: string[]) => void, onHover?: (over: boolean) => void): Promise<() => void> => {
    try {
      return await getCurrentWebview().onDragDropEvent((e) => {
        const p = e.payload;
        if (p.type === "drop") { onHover?.(false); cb(p.paths); }
        else if (p.type === "over" || p.type === "enter") onHover?.(true);
        else onHover?.(false);
      });
    } catch {
      return () => {}; // hors Tauri (navigateur / tests)
    }
  },
};

