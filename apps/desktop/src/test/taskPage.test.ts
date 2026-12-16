import { describe, expect, it } from "vitest";
import { SharedApiError, taskConflictOf, type TaskConflictBody } from "../lib/sharedApi";
import type { CollaborationTask } from "../types";
import { parseRoute, routePath, taskPath } from "../web/router";
import { pageKey, pageTitle } from "../web/pageTitle";
import { attemptText, conflictingFields, dueAt, formOf, formOfAttempt, isUntouched } from "../web/TaskPage";

const task = (over: Partial<CollaborationTask> = {}): CollaborationTask => ({
  id: "t1", workspace_id: "w1", number: 12, key: "T-12", version: 3, title: "Ship the release", description: "Notes", status: "open", priority: "medium",
  assignee: null, due_at: "2026-12-10T23:59:59Z", ...over,
} as CollaborationTask);

describe("the address of a task", () => {
  it("is the workspace and the task's key, and reads back to the same route", () => {
    expect(taskPath("w 1", "T-12")).toBe("/spaces/w%201/tasks/T-12");
    expect(parseRoute("/spaces/w1/tasks/T-12")).toEqual({ name: "task", workspaceId: "w1", taskKey: "T-12" });
    expect(routePath({ name: "task", workspaceId: "w1", taskKey: "T-12" })).toBe("/spaces/w1/tasks/T-12");
  });

  it("does not take the Tasks tab itself for a task", () => {
    expect(parseRoute("/spaces/w1/tasks")).toEqual({ name: "workspace", workspaceId: "w1", section: "tasks" });
  });

  it("names the page and its key for the tab title and the announcement", () => {
    const route = parseRoute("/spaces/w1/tasks/T-12");
    expect(pageTitle(route, { workspace: "Ops", task: "Ship the release" })).toBe("T-12 Ship the release · Ops");
    expect(pageKey(route)).toBe("task:T-12");
  });
});

describe("a refused save", () => {
  const attempted: TaskConflictBody["attempted"] = { title: "Ship it", description: "Mine", status: "done", priority: "high", assignee_user_id: null, artifact_id: null, due_at: null };

  it("is read from the 409 answer: the task as it is now and what was attempted", () => {
    const error = new SharedApiError(409, "This task changed.", "conflict", undefined, { error: { code: "conflict" }, current: task({ version: 4 }), attempted });
    const conflict = taskConflictOf(error);
    expect(conflict?.current.version).toBe(4);
    expect(conflict?.attempted.title).toBe("Ship it");
  });

  it("is not a conflict when it is another error, or a 409 without the task", () => {
    expect(taskConflictOf(new SharedApiError(500, "Broken."))).toBeNull();
    expect(taskConflictOf(new SharedApiError(409, "Taken.", "conflict", undefined, { error: {} }))).toBeNull();
    expect(taskConflictOf(new Error("x"))).toBeNull();
  });

  it("shows only the fields where my change differs from the task now", () => {
    const current = formOf(task({ title: "Ship the release", description: "Theirs", status: "blocked" }));
    const mine = formOfAttempt(attempted);
    expect(conflictingFields(mine, current)).toEqual(["title", "description", "status", "priority", "dueDate"]);
    expect(conflictingFields(current, current)).toEqual([]);
  });

  it("keeps the named state that was chosen, and falls back to the status from an older server", () => {
    expect(formOfAttempt({ ...attempted, state_id: "review" }).stateId).toBe("review");
    expect(formOfAttempt({ ...attempted, state_id: undefined }).stateId).toBe(attempted.status);
  });

  it("keeps everything that was typed in the text to copy", () => {
    const text = attemptText(formOfAttempt({ ...attempted, assignee_user_id: "u2" }), (id) => (id === "u2" ? "Grace" : "someone"));
    expect(text).toContain("Title: Ship it");
    expect(text).toContain("Assignee: Grace");
    expect(text).toContain("Due date: none");
    expect(text.endsWith("Description:\nMine")).toBe(true);
  });
});

describe("the form of a task", () => {
  it("is untouched until something is typed, so a change from elsewhere may replace it", () => {
    const base = task();
    const form = formOf(base);
    expect(isUntouched(form, base)).toBe(true);
    expect(isUntouched({ ...form, title: "Ship the release today" }, base)).toBe(false);
  });

  it("takes the date part of the due time", () => {
    expect(formOf(task({ due_at: "2026-12-10T23:59:59Z" })).dueDate).toBe("2026-12-10");
    expect(formOf(task({ due_at: null })).dueDate).toBe("");
  });

  it("sends a picked due date as the day itself", () => {
    expect(dueAt("2026-12-10")).toBe("2026-12-10");
    expect(dueAt("")).toBeUndefined();
  });
});
