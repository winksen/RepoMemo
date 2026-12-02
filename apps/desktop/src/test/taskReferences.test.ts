import { describe, expect, it } from "vitest";
import { parseReferenceValue, referenceValue } from "../web/TaskReferences";

describe("what a task cites", () => {
  it("keeps the kind with the id, so a file and a card with the same id are two options", () => {
    expect(referenceValue("evidence", "a1")).toBe("evidence:a1");
    expect(referenceValue("memory_card", "a1")).toBe("memory_card:a1");
    expect(referenceValue("evidence", "a1")).not.toBe(referenceValue("memory_card", "a1"));
  });

  it("reads a chosen option back, ids with colons included", () => {
    expect(parseReferenceValue("memory_card:m-9")).toEqual({ kind: "memory_card", targetId: "m-9" });
    expect(parseReferenceValue("evidence:a:b")).toEqual({ kind: "evidence", targetId: "a:b" });
  });

  it("reads nothing from an empty or unknown choice", () => {
    expect(parseReferenceValue("")).toBeNull();
    expect(parseReferenceValue("note:x")).toBeNull();
    expect(parseReferenceValue("evidence:")).toBeNull();
  });
});
