import { describe, expect, it } from "vitest";
import { medianText, successText } from "../web/system/Jobs";

describe("how jobs go", () => {
  it("says the share that went well without rounding a failure away", () => {
    expect(successText({ completed: 9999, failed: 1 })).toBe("99%");
    expect(successText({ completed: 3, failed: 0 })).toBe("100%");
    expect(successText({ completed: 0, failed: 0 })).toBe("—");
  });

  it("says the usual time in words", () => {
    expect([null, 0.2, 12.4, 300].map(medianText)).toEqual(["—", "under a second", "12 seconds", "5 minutes"]);
  });
});
