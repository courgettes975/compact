import { describe, expect, it } from "vitest";
import { detectLang, t } from "./index";
import * as mod from "./index";

describe("i18n", () => {
  it("français par défaut", () => {
    expect(detectLang(undefined)).toBe("fr");
    expect(detectLang("de-DE")).toBe("fr");
    expect(detectLang("en-US")).toBe("en");
  });
  it("traduit", () => {
    expect(t("fr", "extract")).toBe("Extraire");
    expect(t("en", "extract")).toBe("Extract");
  });
  it("remplace les variables", () => {
    expect(t("fr", "okExtract", { files: 3 })).toBe("3 fichier(s) extrait(s)");
    expect(t("en", "repaired", { written: 2 })).toBe("Repair: 2 file(s) recovered");
  });
  it("fr et en ont exactement les mêmes clés, sans valeur vide", () => {
    const fr = Object.keys(mod.dictionaries.fr).sort();
    const en = Object.keys(mod.dictionaries.en).sort();
    expect(en).toEqual(fr);
    for (const l of ["fr", "en"] as const)
      for (const v of Object.values(mod.dictionaries[l])) expect(v.trim()).not.toBe("");
  });
});
