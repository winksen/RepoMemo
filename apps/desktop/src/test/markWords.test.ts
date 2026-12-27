import { describe, expect, it } from "vitest";
import { markWords, searchedWords } from "../lib/markWords";

describe("highlights", () => {
  it("marks a word with its other endings and leaves signs out", () => {
    expect(searchedWords('type:code "retry policies" -old')).toEqual(["retry", "policies"]);
    expect(markWords("The policy retries; old stays.", searchedWords("retry policies -old")))
      .toBe("The <mark>policy</mark> <mark>retries</mark>; old stays.");
  });
});
