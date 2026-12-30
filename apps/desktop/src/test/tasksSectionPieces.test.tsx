import { cleanup, render, screen, fireEvent } from "@testing-library/react";
import { afterEach, describe, expect, it, vi } from "vitest";

const data = vi.hoisted(() => ({ tasks: [] as unknown[], asked: [] as { sort?: string }[] }));
vi.mock("../lib/sharedApi", async (original) => ({
  ...(await original<typeof import("../lib/sharedApi")>()),
  createSharedCollaborationTask: vi.fn(),
  createSharedTaskChecklistItem: vi.fn(),
  deleteSharedCollaborationTask: vi.fn(),
  getSharedWorkspaceMetrics: vi.fn(),
  listSharedCollaborationTasks: vi.fn(),
  listSharedTaskChecklist: vi.fn(),
  toggleSharedTaskChecklistItem: vi.fn(),
  updateSharedCollaborationTask: vi.fn(),
}));
vi.mock("../components/ui/toast", () => ({ Toast: () => null, showToast: vi.fn() }));
vi.mock("../web/workspace/data", async (original) => ({
  ...(await original<typeof import("../web/workspace/data")>()),
  useArtifactPicker: () => ({ files: [{ id: "a1", title: "Runbook" }], search: () => undefined, find: () => undefined, known: () => [] }),
  useMembers: () => [[{ user: { id: "u1", display_name: "Ada" } }]],
  useMetrics: () => [null, vi.fn()],
  useTaskPage: (_token: string, _workspace: string, filters: { sort?: string }) => (data.asked.push(filters), [{ tasks: data.tasks, total: data.tasks.length, limit: 50, offset: 0, next_offset: null }, vi.fn(), {}]),
  useTaskViews: () => [[], vi.fn()],
}));

import { ConfirmProvider } from "../components/ui/confirm-dialog";
import { TasksSection } from "../web/workspace/TasksSection";
import { makePage } from "./workspacePage";

afterEach(() => { cleanup(); data.tasks = []; data.asked = []; });

const task = { id: "t1", title: "Fix login", description: "", status: "open", priority: "medium", assignee: null, artifact_id: null, due_at: null, created_by: { id: "u1" }, labels: [], open_blocker_count: 0, child_count: 0, open_child_count: 0 };

function renderTasks(store = new Map<string, unknown>()) {
  return render(<ConfirmProvider><TasksSection page={makePage({ section: "tasks", store })} /></ConfirmProvider>);
}

describe("tasks on the shared pieces", () => {
  it("labels the fields of the create form and marks the title as required", () => {
    renderTasks();
    expect((screen.getByLabelText("Title") as HTMLInputElement).required).toBe(true);
    for (const label of ["Description", "Priority", "Assignee", "Related evidence", "Due date"]) {
      expect(screen.getByLabelText(label).closest(".rm-field")).not.toBeNull();
    }
    expect((screen.getByLabelText("Due date") as HTMLInputElement).type).toBe("date");
  });

  it("shows checklist steps as shared checkboxes with their labels and an empty state without steps", () => {
    data.tasks = [task];
    const withSteps = new Map<string, unknown>([["tasks.expandedTaskId", "t1"], ["tasks.taskChecklists", { t1: [{ id: "c1", task_id: "t1", body: "Write tests", completed_at: null }, { id: "c2", task_id: "t1", body: "Ship it", completed_at: "2026-10-01T00:00:00Z" }] }]]);
    renderTasks(withSteps);
    expect(screen.getByRole("checkbox", { name: "Write tests" }).getAttribute("aria-checked")).toBe("false");
    expect(screen.getByRole("checkbox", { name: "Ship it" }).getAttribute("aria-checked")).toBe("true");
    expect((screen.getByLabelText("New checklist step") as HTMLInputElement).required).toBe(true);
    cleanup();
    renderTasks(new Map<string, unknown>([["tasks.expandedTaskId", "t1"]]));
    expect(screen.getByText("No steps yet").closest(".rm-empty-state")).not.toBeNull();
  });

  it("deletes a task from an icon button that names it", () => {
    data.tasks = [task];
    renderTasks();
    expect(screen.getByRole("button", { name: "Delete Fix login" }).className).toContain("rm-icon-button");
  });

  it("asks the server for priority order, and for the order a person chose", async () => {
    renderTasks();
    // The order is behind Filters (V0.11.360).
    fireEvent.click(screen.getByRole("button", { name: "Filters" }));
    expect(await screen.findByRole("combobox", { name: "Sort tasks" })).toBeTruthy();
    expect(data.asked[data.asked.length - 1]?.sort).toBe("priority");
    cleanup();
    renderTasks(new Map<string, unknown>([["tasks.taskSort", "title"]]));
    expect(data.asked[data.asked.length - 1]?.sort).toBe("title");
  });
});
