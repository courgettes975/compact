import { describe, expect, it } from "vitest";
import { applyTheme, loadTheme, resolveTheme, saveTheme } from "./theme";

describe("thème", () => {
  it("auto suit le système, sinon le choix gagne", () => {
    expect(resolveTheme("auto", true)).toBe("dark");
    expect(resolveTheme("auto", false)).toBe("light");
    expect(resolveTheme("light", true)).toBe("light");
    expect(resolveTheme("dark", false)).toBe("dark");
  });
  it("applique sur l'élément racine", () => {
    const el = document.createElement("div");
    applyTheme("dark", false, el);
    expect(el.dataset.theme).toBe("dark");
  });
  it("persiste et ignore les valeurs invalides", () => {
    expect(loadTheme()).toBe("auto");
    saveTheme("dark");
    expect(loadTheme()).toBe("dark");
    localStorage.setItem("compact-cli.theme", "violet");
    expect(loadTheme()).toBe("auto");
  });
});
