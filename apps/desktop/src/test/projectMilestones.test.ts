import { describe, expect, it } from "vitest";
import { milestoneCounts, milestoneState } from "../web/ProjectMilestones";

describe("what a milestone counts", () => {
  it("says what is done, what remains and what is overdue, out of how many", () => {
    expect(milestoneCounts({ task_count: 0, done_count: 0, remaining_count: 0, overdue_task_count: 0 })).toBe("No tasks counted yet");
    expect(milestoneCounts({ task_count: 5, done_count: 3, remaining_count: 2, overdue_task_count: 0 })).toBe("3 done, 2 remaining of 5");
    expect(milestoneCounts({ task_count: 5, done_count: 1, remaining_count: 4, overdue_task_count: 2 })).toBe("1 done, 4 remaining, 2 overdue of 5");
  });
  it("is complete, overdue or open", () => {
    expect(milestoneState({ completed: true, overdue: false })).toBe("Complete");
    expect(milestoneState({ completed: false, overdue: true })).toBe("Overdue");
    expect(milestoneState({ completed: false, overdue: false })).toBe("Open");
  });
});
