import { describe, expect, it } from "vitest";
import { healthLabel, snapshotLine } from "../web/ProjectUpdates";

describe("a project update in words", () => {
  it("names the three healths the author may choose, and nothing else is picked for them", () => {
    expect(healthLabel("on_track")).toBe("On track");
    expect(healthLabel("at_risk")).toBe("At risk");
    expect(healthLabel("blocked")).toBe("Blocked");
  });
  it("gives the counts an update was written against", () => {
    expect(snapshotLine({ task_count: 10, done_count: 4, open_count: 6, blocked_count: 1, overdue_count: 2, milestones: [] })).toBe("4 of 10 tasks done, 6 open, 1 blocked, 2 overdue");
  });
});
