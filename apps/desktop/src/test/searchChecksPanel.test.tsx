import { describe, expect, it } from "vitest";
import { scoreText } from "../components/SearchChecksPanel";
import type { SearchCheck } from "../types";

const check = (place: number | null) => ({ id: "", query: "", artifact_id: "", artifact_title: "", place, checked_at: null }) as SearchCheck;

describe("the score of the test questions", () => {
  it("counts the questions that were run, 0 being a file that was not found", () => {
    expect(scoreText([check(null)])).toBe("");
    expect(scoreText([check(1), check(4), check(0), check(null)])).toBe("2 of 3 found, 1 first");
  });
});
