import { describe, expect, it } from "vitest";
import { resultsCsv } from "../lib/resultsExport";
import type { SearchResult } from "../types";

describe("results export", () => {
  it("keeps a formula as text and links the file", () => {
    const hit = { artifact_id: "a1", title: "=2+2", path: "n.md", snippet: 'say "hi"', start_line: 3, end_line: 4 } as SearchResult;
    const csv = resultsCsv([hit], "https://x", "w1");
    expect(csv).toContain(`"'=2+2"`);
    expect(csv).toContain(`"say ""hi"""`);
    expect(csv).toContain("https://x/workspaces/w1/artifacts/a1");
  });
});
