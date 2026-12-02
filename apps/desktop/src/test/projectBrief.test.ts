import { describe, expect, it } from "vitest";
import { briefSummary } from "../web/ProjectBrief";

describe("what a project's brief is made of", () => {
  it("says so in words, so the goal can be explained from it", () => {
    expect(briefSummary({ cards: 0, files: 0 })).toBe("Nothing is cited yet.");
    expect(briefSummary({ cards: 1, files: 0 })).toBe("Cites 1 decision.");
    expect(briefSummary({ cards: 2, files: 3 })).toBe("Cites 2 decisions and 3 files.");
    expect(briefSummary({ cards: 0, files: 1 })).toBe("Cites 1 file.");
  });
});
