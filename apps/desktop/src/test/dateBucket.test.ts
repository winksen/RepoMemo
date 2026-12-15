import { describe, expect, it } from "vitest";
import { dateBucket } from "../web/format";

describe("chats by date", () => {
  const now = new Date(2026, 11, 14, 15, 0);
  it("puts a moment in Today, Yesterday, This week or Older", () => {
    expect(dateBucket(new Date(2026, 11, 14, 8, 0).toISOString(), now)).toBe("Today");
    expect(dateBucket(new Date(2026, 11, 13, 23, 0).toISOString(), now)).toBe("Yesterday");
    expect(dateBucket(new Date(2026, 11, 9, 12, 0).toISOString(), now)).toBe("This week");
    expect(dateBucket(new Date(2026, 11, 1, 12, 0).toISOString(), now)).toBe("Older");
  });
});
