import { describe, expect, it } from "vitest";
import { captureTitle, lastUsedFirst } from "../lib/capture";

describe("capture", () => {
  it("titles a note by its first line", () => {
    expect(captureTitle("\n\n## Call the printer\nabout the toner")).toBe("Call the printer");
    expect(captureTitle("   ")).toBe("Captured note");
    expect(captureTitle("x".repeat(200))).toHaveLength(80);
  });

  it("puts the workspace used last at the top and keeps the order of the rest", () => {
    expect(lastUsedFirst(["a", "b", "c"], (item) => item, "c")).toEqual(["c", "a", "b"]);
    expect(lastUsedFirst(["a", "b"], (item) => item, null)).toEqual(["a", "b"]);
  });
});
