import { describe, expect, it } from "vitest";
import { EMPTY_TASK_QUERY } from "../lib/sharedApi";
import type { TaskView } from "../types";
import { currentTaskQuery, describeTaskQuery, orderTaskViews } from "../web/workspace/taskViews";

const person = (id: string, name: string) => ({ id, email: `${id}@example.com`, display_name: name });
const view = (id: string, name: string, ownerId: string, query = EMPTY_TASK_QUERY): TaskView => ({
  id, workspace_id: "w1", name, query, shared: false, owner: person(ownerId, ownerId), created_at: "2026-12-02T10:00:00Z", updated_at: "2026-12-02T10:00:00Z",
});
const unset = { q: "", status: "all", priority: "all", assignee: "all", sort: "priority" };

describe("the filters a view is saved with", () => {
  it("are the controls that are set, and nothing for the ones that are not", () => {
    const query = currentTaskQuery(undefined, { ...unset, q: "  release ", status: "blocked", assignee: "me", sort: "due" });
    expect(query).toMatchObject({ q: "release", status: ["blocked"], assignee: "me", sort: "due", priority: [], project_id: null });
  });

  it("keep the view's own filters where a control is unset, and let a control that is set replace them", () => {
    const base = view("v1", "Mine", "u1", { ...EMPTY_TASK_QUERY, status: ["open", "blocked"], assignee: "me", project_id: "p1", sort: "updated" });
    expect(currentTaskQuery(base, unset)).toMatchObject({ status: ["open", "blocked"], assignee: "me", project_id: "p1", sort: "updated" });
    expect(currentTaskQuery(base, { ...unset, status: "done" })).toMatchObject({ status: ["done"], assignee: "me", project_id: "p1" });
  });
});

describe("a view in words", () => {
  const names = (id: string) => (id === "u2" ? "Grace" : "someone");

  it("says what it filters by and how it sorts", () => {
    const text = describeTaskQuery({ ...EMPTY_TASK_QUERY, status: ["open", "in_progress"], priority: ["urgent"], assignee: "u2", q: "release", sort: "due" }, names);
    expect(text).toBe("status Open or In progress, priority urgent, assigned to Grace, “release” in the title, due soonest");
  });

  it("says whoever opens it for me, so a shared view is not read as the owner's", () => {
    expect(describeTaskQuery({ ...EMPTY_TASK_QUERY, assignee: "me" }, names)).toBe("assigned to whoever opens it");
  });

  it("says all tasks when it filters nothing", () => {
    expect(describeTaskQuery(EMPTY_TASK_QUERY, names)).toBe("all tasks");
  });
});

describe("the list of views", () => {
  it("puts the person's own first and then the shared ones, each by name", () => {
    const ordered = orderTaskViews([view("c", "Zeta", "u2"), view("b", "Beta", "u1"), view("a", "Alpha", "u1"), view("d", "Alpha", "u2")], "u1");
    expect(ordered.own.map((entry) => entry.name)).toEqual(["Alpha", "Beta"]);
    expect(ordered.shared.map((entry) => entry.name)).toEqual(["Alpha", "Zeta"]);
  });
});
