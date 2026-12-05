import { describe, expect, it } from "vitest";
import { chainWords } from "../web/system/Audit";

describe("what checking the audit chain says", () => {
  it("says it holds, over how many events", () => {
    expect(chainWords({ checked: 12, head: "abc", first_break: null })).toBe("The chain holds over 12 events.");
  });
  it("names the first break and what is wrong there", () => {
    expect(chainWords({ checked: 12, head: null, first_break: { id: "e", created_at: "2026-12-05T10:00:00Z", reason: "changed" } })).toContain("it was changed");
    expect(chainWords({ checked: 12, head: null, first_break: { id: "e", created_at: "t", reason: "missing_before" } })).toContain("missing");
  });
});
