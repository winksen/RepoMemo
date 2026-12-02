import { describe, expect, it } from "vitest";
import { trackerStateWords } from "../web/TrackerFollowUps";

describe("the tracker's state", () => {
  it("is said as the tracker's, with who says it and when, so it is never taken for the task's status", () => {
    const text = trackerStateWords({ state: "closed", source_name: "Acme issues", synced_at: "2026-12-02T10:00:00Z" });
    expect(text).toContain("Acme issues says this is closed");
    expect(text).toContain("belongs to the tracker");
  });
});
