import { describe, expect, it } from "vitest";
import { parentField } from "../lib/sharedApi";
import { childSummary } from "../web/TaskRelations";

describe("where a task sits under another", () => {
  it("is not sent when it is left out, so a save never moves a task", () => {
    expect(parentField({})).toEqual({});
  });
  it("is sent as the parent's id, or as an empty string to take the task out", () => {
    expect(parentField({ parentTaskId: "t9" })).toEqual({ parent_task_id: "t9" });
    expect(parentField({ parentTaskId: "" })).toEqual({ parent_task_id: "" });
  });
});

describe("how far the sub-tasks have come", () => {
  it("says so in words", () => {
    expect(childSummary([])).toBe("No sub-tasks.");
    expect(childSummary([{ status: "done" }, { status: "open" }, { status: "blocked" }])).toBe("2 of 3 sub-tasks are still open.");
    expect(childSummary([{ status: "open" }])).toBe("1 of 1 sub-tasks is still open.");
    expect(childSummary([{ status: "done" }, { status: "done" }])).toBe("All 2 sub-tasks are done.");
  });
});
