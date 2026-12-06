import { describe, expect, it } from "vitest";
import { baseName, formatSize, joinPath, stem } from "./format";

describe("format", () => {
  it("tailles", () => {
    expect(formatSize(0)).toBe("0 o");
    expect(formatSize(1023)).toBe("1023 o");
    expect(formatSize(1536, "fr")).toBe("1.5 Kio");
    expect(formatSize(5 * 1024 * 1024, "en")).toBe("5.0 MiB");
    expect(formatSize(300 * 1024 ** 3, "en")).toBe("300 GiB");
  });
  it("chemins Windows et POSIX", () => {
    expect(baseName("C:\\a\\b\\x.zip")).toBe("x.zip");
    expect(baseName("/a/b/x.zip")).toBe("x.zip");
    expect(stem("D:\\d\\data.tar.gz")).toBe("data");
    expect(stem("/d/data.tar.xz")).toBe("data");
    expect(stem("photos.7z")).toBe("photos");
    expect(joinPath("C:\\out\\", "x")).toBe("C:\\out\\x");
    expect(joinPath("/out", "x")).toBe("/out/x");
  });
});
