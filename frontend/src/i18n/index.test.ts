import { describe, expect, it } from "vitest";
import { detectLang, t } from "./index";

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
});
