import { describe, expect, it } from "vitest";
import type { TaskBoardView } from "../lib/sharedApi";
import { moveCard, moveRefusal } from "../web/TaskBoard";

const column = (id: string, name: string, category: string, tasks: Array<{ id: string }>) => ({
  state: { id, workspace_id: "w", name, category, builtin: true, position: 0, task_count: tasks.length },
  tasks: tasks.map((task) => ({ ...task, state_id: id, state_name: name, status: category, title: task.id, version: 1 })),
  total: tasks.length,
  next_offset: null,
});
const board = { total: 3, columns: [column("open", "Open", "open", [{ id: "a" }, { id: "b" }]), column("done", "Done", "done", [{ id: "c" }])] } as unknown as TaskBoardView;

describe("moving a card on the board", () => {
  it("puts it in exactly one column, the target's, with the counts following", () => {
    const next = moveCard(board, "a", "done");
    expect(next.columns[0].tasks.map((task) => task.id)).toEqual(["b"]);
    expect(next.columns[1].tasks.map((task) => task.id)).toEqual(["a", "c"]);
    expect([next.columns[0].total, next.columns[1].total]).toEqual([1, 2]);
    expect(next.columns[1].tasks[0].state_name).toBe("Done");
    expect(next.total).toBe(3);
  });

  it("changes nothing for an unknown card, an unknown column or the column it is already in", () => {
    expect(moveCard(board, "zzz", "done")).toBe(board);
    expect(moveCard(board, "a", "nowhere")).toBe(board);
    expect(moveCard(board, "a", "open")).toBe(board);
  });

  it("does not touch the board it was given, so a refused move can put the old one back", () => {
    moveCard(board, "a", "done");
    expect(board.columns[0].tasks).toHaveLength(2);
  });
});

describe("what a refused move says", () => {
  it("says the task changed when the version was stale", () => {
    expect(moveRefusal({ status: 409 }, "Ship")).toContain("changed by someone else");
  });
  it("says the person may not move it when forbidden", () => {
    expect(moveRefusal({ status: 403 }, "Ship")).toContain("may not move");
  });
  it("gives the server's reason otherwise, and says the card was put back", () => {
    expect(moveRefusal({ status: 400, message: "No such column." }, "Ship")).toBe("No such column. “Ship” was put back.");
  });
});
