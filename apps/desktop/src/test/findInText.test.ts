import { describe, expect, it } from "vitest";
import { splitOnWords } from "../lib/findInText";

describe("find in a file", () => {
  it("takes the words as typed, not as a pattern, across line breaks", () => {
    expect(splitOnWords("A(b) a(B) ab", "a(b)")).toEqual(["", "A(b)", " ", "a(B)", " ab"]);
    expect(splitOnWords("one\n  two", "one two")).toEqual(["", "one\n  two", ""]);
  });
});
