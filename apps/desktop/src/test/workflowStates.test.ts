import { describe, expect, it } from "vitest";
import { stateField, type WorkflowStateView } from "../lib/sharedApi";
import { moveTargets } from "../web/WorkflowStates";

const state = (id: string, name: string, category: WorkflowStateView["category"], builtin: boolean): WorkflowStateView => ({ id, workspace_id: "w", name, category, builtin, position: 0, task_count: 0 });

describe("where the tasks of a removed state can go", () => {
  const states = [state("open", "Open", "open", true), state("done", "Done", "done", true), state("s1", "Review", "in_progress", false), state("s2", "Waiting", "blocked", false)];
  it("is every other state, the named ones with the category they count as", () => {
    expect(moveTargets(states, "s1")).toEqual([
      { label: "Open", value: "open" }, { label: "Done", value: "done" }, { label: "Waiting (blocked)", value: "s2" },
    ]);
  });
});

describe("a task save naming a state", () => {
  it("sends the state only when one is chosen", () => {
    expect(stateField({})).toEqual({});
    expect(stateField({ stateId: "s1" })).toEqual({ state_id: "s1" });
  });
});
