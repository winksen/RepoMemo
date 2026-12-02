import { describe, expect, it } from "vitest";
import { IMPORT_MAX_BYTES, IMPORT_MAX_FILES, importLimitProblem, importSummary, relativeImportPath } from "../web/settings/ImportPanel";

describe("the path of a file in an import", () => {
  it("drops the chosen folder's own name, so files land as they sit in it", () => {
    expect(relativeImportPath("wiki/guides/setup.md")).toBe("guides/setup.md");
    expect(relativeImportPath("wiki/readme.md")).toBe("readme.md");
    expect(relativeImportPath("readme.md")).toBe("readme.md");
  });
});

describe("what one import takes", () => {
  it("says so before anything is sent when there is too much", () => {
    expect(importLimitProblem(0, 0)).toBe("No file was chosen.");
    expect(importLimitProblem(10, 1000)).toBeNull();
    expect(importLimitProblem(IMPORT_MAX_FILES + 1, 10)).toContain("too many");
    expect(importLimitProblem(10, IMPORT_MAX_BYTES + 1)).toContain("too much");
  });
});

describe("the report in a sentence", () => {
  it("counts what is new, replaced, unchanged and refused, and the links", () => {
    expect(importSummary({ source_key: "k", dry_run: true, committed: false, files: 12, create: 8, replace: 2, unchanged: 1, skipped: 1, folders: 3, links_resolved: 20, links_broken: 2, notes: [], entries: [] })).toBe("12 files: 8 new, 2 replaced, 1 unchanged, 1 refused; 20 links kept, 2 broken");
  });
});
