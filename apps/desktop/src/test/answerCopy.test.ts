import { describe, expect, it } from "vitest";
import { answerCopyText, answerExportMarkdown } from "../lib/answerExport";
import type { Citation } from "../types";

const citation: Citation = { artifact_id: "a1", chunk_id: "c1", title: "Retry", path: "docs/retry.md", start_line: 3, end_line: 5, confidence: null, commit: null, last_author: null, last_changed_at: null, locator: null };

describe("a CAIRN answer taken elsewhere", () => {
  it("copies the text with its sources", () => {
    expect(answerCopyText("Three tries.\n", [citation])).toBe("Three tries.\n\nSources:\n1. Retry (docs/retry.md, lines 3-5)");
    expect(answerCopyText("Nothing cited.", [])).toBe("Nothing cited.");
  });
  it("exports citations as links", async () => {
    const markdown = await answerExportMarkdown("How many?", { answer_markdown: "Three.", citations: [citation] },
      async () => ({ sourceId: "s1", reviewStatus: "verified", headingPath: null, contentHash: "0123456789abcdef" }),
      (cited) => `https://memo.example/${cited.artifact_id}`);
    expect(markdown).toContain("[Retry](https://memo.example/a1)");
  });
});
