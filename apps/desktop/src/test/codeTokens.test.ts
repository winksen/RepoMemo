import { describe, expect, it } from "vitest";
import { codeTokens } from "../lib/codeTokens";

describe("codeTokens", () => {
  it("tells comments, strings, numbers and keywords apart, and keeps every character", () => {
    const line = `const url = "http://x" + 42; // fetch it`;
    const tokens = codeTokens(line, "TypeScript");
    expect(tokens.map((token) => token.text).join("")).toBe(line);
    expect(tokens.filter((token) => token.kind !== "plain").map((token) => token.kind)).toEqual(["keyword", "string", "number", "comment"]);
  });

  it("reads # as a comment only where the language does", () => {
    expect(codeTokens("#[derive]", "Rust")[0].kind).toBe("plain");
    expect(codeTokens("# note", "Python")[0].kind).toBe("comment");
  });
});
