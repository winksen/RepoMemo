import { describe, expect, it } from "vitest";
import type { BulkResultView } from "../lib/sharedApi";
import { buildBulkChanges, remainingSelection, resultSummary } from "../web/TaskBulkBar";

const none = { assignee: "__none__", addLabel: "__none__", removeLabel: "__none__", clearMilestone: false };

describe("the change the bar sends", () => {
  it("holds only what was chosen, so everything else changes nothing", () => {
    expect(buildBulkChanges(none)).toEqual({});
    expect(buildBulkChanges({ ...none, assignee: "u2", addLabel: "l1" })).toEqual({ assignee_user_id: "u2", add_label_ids: ["l1"] });
  });
  it("unassigns with an empty string and takes tasks out of their milestone the same way", () => {
    expect(buildBulkChanges({ ...none, assignee: "__unassign__", clearMilestone: true })).toEqual({ assignee_user_id: "", milestone_id: "" });
  });
});

const result = (over: Partial<BulkResultView> = {}): BulkResultView => ({
  dry_run: false, requested: 3, succeeded: 1, refused: 1, unchanged: 1,
  items: [
    { task_id: "a", key: "T-1", title: "A", outcome: "ok", reason: null },
    { task_id: "b", key: "T-2", title: "B", outcome: "refused", reason: "Someone changed it." },
    { task_id: "c", key: "T-3", title: "C", outcome: "unchanged", reason: null },
  ],
  ...over,
});

describe("after a bulk change", () => {
  it("keeps the refused tasks selected and drops the rest", () => {
    expect(remainingSelection(result())).toEqual(["b"]);
  });
  it("says what happened to each group, as a preview or as done", () => {
    expect(resultSummary(result())).toBe("1 changed, 1 already so, 1 refused");
    expect(resultSummary(result({ dry_run: true }))).toBe("1 would change, 1 already so, 1 refused");
  });
});
