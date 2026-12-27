import { describe, expect, it } from "vitest";
import { progressText } from "../components/EmbeddingProgressSettings";

describe("the progress of search by meaning", () => {
  it("says what is left and how long it takes", () => {
    const at = { configured: true, embedded: 100, total: 400, per_minute: 100, stopped: false };
    expect(progressText(at)).toContain("about 3 min left");
    expect(progressText({ ...at, stopped: true })).toContain("Stopped");
    expect(progressText({ ...at, per_minute: 0 })).toContain("Waiting");
    expect(progressText({ ...at, embedded: 400 })).not.toContain("left");
  });
});
