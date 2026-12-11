import { describe, expect, it } from "vitest";
import { groupDecisions } from "../web/workspace/DecisionsSection";
import type { DecisionEntry } from "../types";

function entry(id: string, status: string, replaces: string[] = [], supersededBy: string | null = null): DecisionEntry {
  return { artifact_id: id, title: `Decision ${id}`, path: `decisions/${id}.md`, status, decided_on: "2026-01-01", deciders: ["Ana"], superseded_by: supersededBy ? { id: supersededBy, title: `Decision ${supersededBy}` } : null, replaces: replaces.map((from) => ({ id: from, title: `Decision ${from}` })), tasks: 0, projects: 0, cards: 0 };
}

const chain = [entry("c", "accepted", ["b"]), entry("b", "superseded", ["a"], "c"), entry("a", "superseded", [], "b"), entry("d", "proposed")];

describe("groupDecisions", () => {
  it("folds the decisions a current one replaced under it, the nearest first", () => {
    const groups = groupDecisions(chain, "all");
    expect(groups.map((group) => group.decision.artifact_id)).toEqual(["c", "d"]);
    expect(groups[0].earlier.map((earlier) => earlier.artifact_id)).toEqual(["b", "a"]);
    expect(groups[1].earlier).toEqual([]);
  });

  it("lists the decisions of one status on their own, none folded", () => {
    expect(groupDecisions(chain, "superseded").map((group) => group.decision.artifact_id)).toEqual(["b", "a"]);
    expect(groupDecisions(chain, "superseded").every((group) => group.earlier.length === 0)).toBe(true);
    expect(groupDecisions(chain, "rejected")).toEqual([]);
  });

  it("does not loop on a chain that replaces itself", () => {
    const loop = [entry("x", "accepted", ["y"], "y"), entry("y", "accepted", ["x"], "x")];
    const groups = groupDecisions(loop, "all");
    expect(groups.map((group) => group.decision.artifact_id)).toEqual(["x"]);
    expect(groups[0].earlier.map((earlier) => earlier.artifact_id)).toEqual(["y"]);
  });
});
