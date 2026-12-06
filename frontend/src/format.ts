/** Taille lisible (unités binaires, affichées Kio/Mio… en FR, KiB/MiB… en EN). */
export function formatSize(bytes: number, lang: "fr" | "en" = "fr"): string {
  const units = lang === "fr" ? ["o", "Kio", "Mio", "Gio", "Tio"] : ["B", "KiB", "MiB", "GiB", "TiB"];
  let v = bytes;
  let i = 0;
  while (v >= 1024 && i < units.length - 1) {
    v /= 1024;
    i++;
  }
  const n = i === 0 ? String(Math.round(v)) : v.toFixed(v >= 10 ? 0 : 1);
  return `${n} ${units[i]}`;
}

/** Dernier segment d'un chemin Windows ou POSIX. */
export function baseName(p: string): string {
  return p.split(/[\\/]/).filter(Boolean).pop() ?? p;
}

/** Nom sans extension d'archive (.tar.gz, .tar.xz gérés). */
export function stem(p: string): string {
  return baseName(p).replace(/\.(tar\.(gz|xz)|[^.]+)$/i, "");
}

/** Concatène en réutilisant le séparateur du chemin de base. */
export function joinPath(dir: string, name: string): string {
  const sep = dir.includes("\\") ? "\\" : "/";
  return dir.replace(/[\\/]+$/, "") + sep + name;
}
