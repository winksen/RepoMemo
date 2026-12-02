import { describe, expect, it } from "vitest";
import { limitWords, parseLimit, totalsByKind } from "../web/settings/AiUsagePanel";

describe("the AI calls of a workspace", () => {
  it("adds the days up by kind, the busiest first, so the numbers are the server's", () => {
    const days = [
      { day: "2026-12-02", calls: 7, refused: 1, kinds: [{ kind: "embedding", calls: 5, refused: 1 }, { kind: "image_description", calls: 2, refused: 0 }] },
      { day: "2026-12-01", calls: 4, refused: 0, kinds: [{ kind: "embedding", calls: 4, refused: 0 }] },
    ];
    expect(totalsByKind(days)).toEqual([{ kind: "embedding", calls: 9, refused: 1 }, { kind: "image_description", calls: 2, refused: 0 }]);
    expect(totalsByKind([])).toEqual([]);
  });
});

describe("the limit", () => {
  it("says where it comes from", () => {
    expect(limitWords({ limit: 0, limit_source: "none" })).toBe("No daily limit.");
    expect(limitWords({ limit: 200, limit_source: "workspace" })).toBe("Limit set for this workspace: 200 calls a day.");
    expect(limitWords({ limit: 500, limit_source: "server" })).toBe("The server's default limit: 500 calls a day.");
  });
  it("is read from what is typed: a number, 0 for none, or nothing for the server's default", () => {
    expect(parseLimit("")).toBeNull();
    expect(parseLimit(" 250 ")).toBe(250);
    expect(parseLimit("0")).toBe(0);
    expect(parseLimit("-3")).toBe("invalid");
    expect(parseLimit("12.5")).toBe("invalid");
    expect(parseLimit("2000000")).toBe("invalid");
  });
});
