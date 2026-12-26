import { describe, expect, it } from "vitest";
import { completeFilter, takeFilters } from "../web/typedFilters";

const KNOWN = {
  type: [{ label: "Code", value: "code_file" }],
  in: [{ label: "Release notes", value: "f1" }],
  by: "text" as const,
  after: "day" as const,
};

describe("takeFilters", () => {
  it("takes known filters out of the words", () => {
    expect(takeFilters("retry type:code in:\"release notes\" policy", KNOWN)).toEqual({
      text: "retry policy",
      filters: [{ name: "type", value: "code_file" }, { name: "in", value: "f1" }],
    });
    expect(takeFilters("by:ana after:2025-03-01 port", KNOWN).filters).toHaveLength(2);
  });
  it("leaves phrases, addresses and unknown values among the words", () => {
    for (const text of ["\"see type:code here\"", "https://a.b type:movie", "after:soon constructor:x"]) {
      expect(takeFilters(text, KNOWN)).toEqual({ text, filters: [] });
    }
  });
});

describe("completeFilter", () => {
  it("offers names, then values", () => {
    expect(completeFilter("retry ty", KNOWN)).toEqual(["retry type:"]);
    expect(completeFilter("retry in:rel", KNOWN)).toEqual(["retry in:\"Release notes\""]);
    expect(completeFilter("retry", KNOWN)).toEqual([]);
  });
});
