import { EMPTY_TASK_QUERY } from "../../lib/sharedApi";
import type { TaskQuery, TaskView } from "../../types";
import { TASK_COLUMNS } from "../constants";

/** What the Tasks tab's own controls say, as the page keeps them: `all` (or empty) is "not set", and `priority` is the usual sort. */
export interface TaskUiFilters {
  q: string;
  status: string;
  priority: string;
  assignee: string;
  sort: string;
}

/**
 * The filters a view is saved with: the view's own, with each control that is set replacing the view's value for it (the same
 * rule the server uses when a request names a view and other filters). Saving with no view starts from nothing.
 */
export function currentTaskQuery(view: TaskView | undefined, ui: TaskUiFilters): TaskQuery {
  const base = view?.query ?? EMPTY_TASK_QUERY;
  const set = (value: string) => value !== "" && value !== "all";
  return {
    ...base,
    q: ui.q.trim() || base.q,
    status: set(ui.status) ? [ui.status] : base.status,
    priority: set(ui.priority) ? [ui.priority] : base.priority,
    assignee: set(ui.assignee) ? ui.assignee : base.assignee,
    sort: ui.sort !== "priority" ? ui.sort : base.sort,
  };
}

const SORT_LABELS: Record<string, string> = { priority: "priority first", due: "due soonest", updated: "recently updated", number: "task number" };

/** A view's filters in words, for the line under the list; `All tasks` when it filters nothing. `memberName` names an assignee by id. */
export function describeTaskQuery(query: TaskQuery, memberName: (userId: string) => string): string {
  const parts: string[] = [];
  const statusLabel = (status: string) => TASK_COLUMNS.find((column) => column.status === status)?.label ?? status;
  if (query.status.length) parts.push(`status ${query.status.map(statusLabel).join(" or ")}`);
  if (query.priority.length) parts.push(`priority ${query.priority.join(" or ")}`);
  if (query.assignee === "me") parts.push("assigned to whoever opens it");
  else if (query.assignee === "none") parts.push("unassigned");
  else if (query.assignee) parts.push(`assigned to ${memberName(query.assignee)}`);
  if (query.project_id) parts.push(query.project_id === "none" ? "in no project" : "in one project");
  if (query.milestone_id) parts.push(query.milestone_id === "none" ? "in no milestone" : "in one milestone");
  if (query.label_id) parts.push("with one label");
  if (query.state_id) parts.push("in one state");
  if (query.due_after) parts.push(`due on or after ${query.due_after}`);
  if (query.due_before) parts.push(`due on or before ${query.due_before}`);
  if (query.overdue) parts.push("overdue");
  if (query.q) parts.push(`“${query.q}” in the title`);
  const filters = parts.length ? parts.join(", ") : "all tasks";
  return query.sort ? `${filters}, ${SORT_LABELS[query.sort] ?? query.sort}` : filters;
}

/** The views in the order the picker lists them: the person's own first, then the ones others shared, each by name. */
export function orderTaskViews(views: TaskView[], userId: string): { own: TaskView[]; shared: TaskView[] } {
  const byName = (a: TaskView, b: TaskView) => a.name.localeCompare(b.name) || a.id.localeCompare(b.id);
  return {
    own: views.filter((view) => view.owner.id === userId).sort(byName),
    shared: views.filter((view) => view.owner.id !== userId).sort(byName),
  };
}
