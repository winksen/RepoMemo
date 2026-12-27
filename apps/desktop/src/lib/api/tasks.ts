// Tasks, checklists and saved searches.

import type {
  ArtifactType,
  CollaborationTask,
  CollaborationTaskPriority,
  CollaborationTaskStatus,
  SavedSearch,
  SharedUser,
  TaskChecklistItem,
  TaskQuery,
  TaskView,
} from "../../types";
import { API_URL, SharedApiError, authFetch, request } from "./core";

export interface CollaborationTaskInput {
  title: string;
  description: string;
  status: CollaborationTaskStatus;
  priority: CollaborationTaskPriority;
  assigneeUserId?: string;
  artifactId?: string;
  dueAt?: string;
  /** The task's `version` when it was read: the save is refused if the task changed since (V0.7.6). */
  expectedVersion?: number;
  /** The task this one is a sub-task of: an id puts it under that task, an empty string takes it out, left out changes nothing (V0.7.8). */
  parentTaskId?: string;
  /** A workflow state (V0.7.11): a built-in id (the category) or a named state; its category becomes the status. */
  stateId?: string;
}

/** The part of a save that says where the task sits under another: nothing when it is left out, so a save never moves a task by accident. */
export function stateField(input: { stateId?: string }): { state_id?: string } {
  return input.stateId ? { state_id: input.stateId } : {};
}

export function parentField(input: { parentTaskId?: string }): { parent_task_id?: string } {
  return input.parentTaskId === undefined ? {} : { parent_task_id: input.parentTaskId };
}

/** What the task list can be narrowed by (V0.11.7); every field is optional and the filters combine. */
export interface TaskListFilters {
  /** Words in the title. */
  q?: string;
  /** One or more categories, comma-separated: `open`, `in_progress`, `blocked`, `done`. */
  status?: string;
  /** One or more priorities, comma-separated. */
  priority?: string;
  /** A user id, `me` or `none`. */
  assignee?: string;
  /** `priority` (the usual order), `due`, `updated` or `number`. */
  sort?: string;
  /** A label id: only the tasks that carry it (V0.11.13). */
  label?: string;
  /** A saved view: its filters apply, and any other field here replaces the view's own. */
  view?: string;
}

/** What one bulk change does to every task chosen; a field left out changes nothing, and an empty string unassigns or clears the milestone. */
export interface BulkTaskChanges {
  assignee_user_id?: string;
  add_label_ids?: string[];
  remove_label_ids?: string[];
  milestone_id?: string;
}

export interface BulkItemView {
  task_id: string;
  key: string;
  title: string;
  /** `ok` (changed, or would be in a preview), `unchanged` or `refused`. */
  outcome: "ok" | "unchanged" | "refused";
  reason: string | null;
}

export interface BulkResultView {
  dry_run: boolean;
  requested: number;
  succeeded: number;
  refused: number;
  unchanged: number;
  items: BulkItemView[];
}

/** Applies one change to up to 100 tasks, each checked for itself; `dryRun` previews it and writes nothing. */
export function bulkSharedTasks(accessToken: string, workspaceId: string, input: { tasks: Array<{ id: string; version: number }>; changes: BulkTaskChanges; dryRun: boolean }): Promise<BulkResultView> {
  return request<BulkResultView>(`/v1/workspaces/${workspaceId}/tasks/bulk`, {
    method: "POST",
    body: JSON.stringify({
      task_ids: input.tasks.map((task) => task.id),
      changes: input.changes,
      expected_versions: Object.fromEntries(input.tasks.map((task) => [task.id, task.version])),
      dry_run: input.dryRun,
    }),
  }, accessToken);
}

/** One column of the board: a workflow state, how many tasks match the filters in it, and the first of them (V0.7.13). */
export interface BoardColumnView {
  state: WorkflowStateView;
  tasks: CollaborationTask[];
  total: number;
  next_offset: number | null;
}

export interface TaskBoardView {
  columns: BoardColumnView[];
  total: number;
}

/** The board: the task list's filtered work grouped by state. The same filters give the same tasks as the list. */
export function getSharedTaskBoard(accessToken: string, workspaceId: string, filters: TaskListFilters): Promise<TaskBoardView> {
  const params = new URLSearchParams();
  for (const [name, value] of Object.entries(filters)) if (value) params.set(name, value);
  params.set("column_limit", "25");
  return request<TaskBoardView>(`/v1/workspaces/${workspaceId}/task-board?${params.toString()}`, {}, accessToken);
}

/** Moves a task to a column. It is the usual save: a stale `expectedVersion` is refused with `409`. */
export function moveSharedTask(accessToken: string, taskId: string, stateId: string, expectedVersion: number): Promise<CollaborationTask> {
  return request<CollaborationTask>(`/v1/tasks/${taskId}/move`, { method: "POST", body: JSON.stringify({ state_id: stateId, expected_version: expectedVersion }) }, accessToken);
}

/** One page of the task list and how many tasks match in all. */
export interface TaskPageResult {
  tasks: CollaborationTask[];
  total: number;
  limit: number;
  offset: number;
  next_offset: number | null;
}

/** The query string of a task-list request: only what is set, so the address of a page says what it filters by. */
export function taskListParams(filters: TaskListFilters, page: { limit: number; offset: number }): string {
  const params = new URLSearchParams();
  for (const [name, value] of Object.entries(filters)) if (value) params.set(name, value);
  params.set("limit", String(page.limit));
  params.set("offset", String(page.offset));
  return params.toString();
}

/** A page of the workspace's tasks, filtered and sorted by the server (`GET /v1/workspaces/{id}/task-list`). */
export function listSharedTaskPage(accessToken: string, workspaceId: string, filters: TaskListFilters, page: { limit: number; offset: number }): Promise<TaskPageResult> {
  return request<TaskPageResult>(`/v1/workspaces/${workspaceId}/task-list?${taskListParams(filters, page)}`, {}, accessToken);
}

/** A filter with nothing set: what a view starts from. The server reads a missing field as unset, but the type names them all. */
export const EMPTY_TASK_QUERY: TaskQuery = {
  project_id: null, milestone_id: null, assignee: null, priority: [], status: [], label_id: null,
  due_before: null, due_after: null, overdue: false, state_id: null, q: null, sort: null,
};

/** The views the person may use: their own and the ones shared with the workspace (V0.11.8). */
export function listSharedTaskViews(accessToken: string, workspaceId: string): Promise<TaskView[]> {
  return request<TaskView[]>(`/v1/workspaces/${workspaceId}/task-views`, {}, accessToken);
}

/** Saves a view under a name. A view keeps filters only, never task ids, so each reader sees what their rights allow. */
export function createSharedTaskView(accessToken: string, workspaceId: string, name: string, query: TaskQuery): Promise<TaskView> {
  return request<TaskView>(`/v1/workspaces/${workspaceId}/task-views`, { method: "POST", body: JSON.stringify({ name, query }) }, accessToken);
}

/** Renames a view and/or replaces its filters (the owner only). */
export function updateSharedTaskView(accessToken: string, viewId: string, name: string, query: TaskQuery): Promise<TaskView> {
  return request<TaskView>(`/v1/task-views/${viewId}`, { method: "PUT", body: JSON.stringify({ name, query }) }, accessToken);
}

/** Shares a view with the workspace, or makes it private again (the owner only). */
export function setSharedTaskViewSharing(accessToken: string, viewId: string, shared: boolean): Promise<TaskView> {
  return request<TaskView>(`/v1/task-views/${viewId}/sharing`, { method: "PUT", body: JSON.stringify({ shared }) }, accessToken);
}

export function deleteSharedTaskView(accessToken: string, viewId: string): Promise<void> {
  return request<void>(`/v1/task-views/${viewId}`, { method: "DELETE" }, accessToken);
}

export function listSharedCollaborationTasks(accessToken: string, workspaceId: string): Promise<CollaborationTask[]> {
  return request<CollaborationTask[]>(`/v1/workspaces/${workspaceId}/tasks`, {}, accessToken);
}

export function createSharedCollaborationTask(accessToken: string, workspaceId: string, input: CollaborationTaskInput): Promise<CollaborationTask> {
  return request<CollaborationTask>(`/v1/workspaces/${workspaceId}/tasks`, {
    method: "POST",
    body: JSON.stringify({
      title: input.title,
      description: input.description,
      status: input.status,
      priority: input.priority,
      assignee_user_id: input.assigneeUserId || null,
      artifact_id: input.artifactId || null,
      due_at: input.dueAt || null,
      ...parentField(input),
      ...stateField(input),
    }),
  }, accessToken);
}

export function updateSharedCollaborationTask(accessToken: string, taskId: string, input: CollaborationTaskInput): Promise<CollaborationTask> {
  return request<CollaborationTask>(`/v1/tasks/${taskId}`, {
    method: "PUT",
    body: JSON.stringify({
      title: input.title,
      description: input.description,
      status: input.status,
      priority: input.priority,
      assignee_user_id: input.assigneeUserId || null,
      artifact_id: input.artifactId || null,
      due_at: input.dueAt || null,
      ...(input.expectedVersion === undefined ? {} : { expected_version: input.expectedVersion }),
      ...parentField(input),
      ...stateField(input),
    }),
  }, accessToken);
}

/** A state a task can be in (V0.7.11), mapped to one of the four stable categories. The built-in states' ids are their categories. */
export interface WorkflowStateView {
  id: string;
  workspace_id: string;
  name: string;
  category: CollaborationTaskStatus;
  builtin: boolean;
  position: number;
  task_count: number;
}

export function listSharedWorkflow(accessToken: string, workspaceId: string): Promise<WorkflowStateView[]> {
  return request<WorkflowStateView[]>(`/v1/workspaces/${workspaceId}/workflow`, {}, accessToken);
}

export function createSharedWorkflowState(accessToken: string, workspaceId: string, name: string, category: string): Promise<WorkflowStateView> {
  return request<WorkflowStateView>(`/v1/workspaces/${workspaceId}/workflow/states`, { method: "POST", body: JSON.stringify({ name, category }) }, accessToken);
}

/** Renames a named state or maps it to another category; its tasks follow the category. */
export function updateSharedWorkflowState(accessToken: string, stateId: string, name: string, category: string): Promise<WorkflowStateView> {
  return request<WorkflowStateView>(`/v1/workflow-states/${stateId}`, { method: "PUT", body: JSON.stringify({ name, category }) }, accessToken);
}

/** Removes a named state; while tasks are in it, `moveTo` (a category or another state) says where they go. */
export function deleteSharedWorkflowState(accessToken: string, stateId: string, moveTo?: string): Promise<void> {
  const query = moveTo ? `?move_to=${encodeURIComponent(moveTo)}` : "";
  return request<void>(`/v1/workflow-states/${stateId}${query}`, { method: "DELETE" }, accessToken);
}

/** A comment on a task (V0.7.4). */
export interface TaskComment {
  id: string;
  task_id: string;
  workspace_id: string;
  author: SharedUser | null;
  body: string;
  created_at: string;
  updated_at: string;
}

/** How a person follows a task: `watching`, `muted` or `default` (a task they created or were given). */
export type TaskWatchMode = "watching" | "muted" | "default";

export function listSharedTaskComments(accessToken: string, taskId: string): Promise<TaskComment[]> {
  return request<TaskComment[]>(`/v1/tasks/${taskId}/comments`, {}, accessToken);
}

/** Adds a comment; every `@` mention of a member who can read the task is told once. */
export function addSharedTaskComment(accessToken: string, taskId: string, body: string): Promise<TaskComment> {
  return request<TaskComment>(`/v1/tasks/${taskId}/comments`, { method: "POST", body: JSON.stringify({ body }) }, accessToken);
}

/** Changes a comment of one's own. */
export function updateSharedTaskComment(accessToken: string, commentId: string, body: string): Promise<TaskComment> {
  return request<TaskComment>(`/v1/task-comments/${commentId}`, { method: "PUT", body: JSON.stringify({ body }) }, accessToken);
}

/** Deletes a comment: the author's, or any when the person owns or administers the workspace. */
export function deleteSharedTaskComment(accessToken: string, commentId: string): Promise<void> {
  return request<void>(`/v1/task-comments/${commentId}`, { method: "DELETE" }, accessToken);
}

export function getSharedTaskWatch(accessToken: string, taskId: string): Promise<{ mode: TaskWatchMode }> {
  return request<{ mode: TaskWatchMode }>(`/v1/tasks/${taskId}/watch`, {}, accessToken);
}

/** Watch a task, mute it, or go back to following it by default. It changes nothing about the task. */
export function setSharedTaskWatch(accessToken: string, taskId: string, mode: TaskWatchMode): Promise<{ mode: TaskWatchMode }> {
  return request<{ mode: TaskWatchMode }>(`/v1/tasks/${taskId}/watch`, { method: "PUT", body: JSON.stringify({ mode }) }, accessToken);
}

/** What a task cites: a file (`evidence`) or a memory card. The title is read each time; `available` is false once the target is gone. */
export interface TaskReference {
  id: string;
  task_id: string;
  kind: "evidence" | "memory_card";
  target_id: string;
  title: string | null;
  available: boolean;
  note: string;
  added_by: SharedUser | null;
  created_at: string;
}

export function listSharedTaskReferences(accessToken: string, taskId: string): Promise<TaskReference[]> {
  return request<TaskReference[]>(`/v1/tasks/${taskId}/references`, {}, accessToken);
}

/** Adds a citation (a task may cite up to 50; the same item twice is refused). */
export function addSharedTaskReference(accessToken: string, taskId: string, input: { kind: "evidence" | "memory_card"; targetId: string; note?: string }): Promise<TaskReference> {
  return request<TaskReference>(`/v1/tasks/${taskId}/references`, { method: "POST", body: JSON.stringify({ kind: input.kind, target_id: input.targetId, note: input.note ?? "" }) }, accessToken);
}

export function removeSharedTaskReference(accessToken: string, taskId: string, referenceId: string): Promise<void> {
  return request<void>(`/v1/tasks/${taskId}/references/${referenceId}`, { method: "DELETE" }, accessToken);
}

/** A task that cites a file or a card, as that item's page lists it. */
export interface CitingTask {
  task_id: string;
  key: string;
  title: string;
  status: CollaborationTaskStatus;
  assignee_name: string | null;
  project_id: string | null;
  project_name: string | null;
  created_at: string;
}

/** The tasks that cite a file or a memory card: the other direction of a task's references. */
export function listSharedTasksCiting(accessToken: string, workspaceId: string, kind: "evidence" | "memory_card", targetId: string): Promise<CitingTask[]> {
  return request<CitingTask[]>(`/v1/workspaces/${workspaceId}/tasks/citing?kind=${kind}&target_id=${encodeURIComponent(targetId)}`, {}, accessToken);
}

/** The colours a label can have, by name (the server holds the exact pairs and checks their contrast). */
export const LABEL_COLOR_NAMES = ["gray", "red", "orange", "yellow", "green", "teal", "blue", "purple", "pink"] as const;

/** A workspace's label with how many tasks carry it (V0.7.10). It organizes and filters; it never decides who can see a task. */
export interface TaskLabel {
  id: string;
  workspace_id: string;
  name: string;
  color: string;
  background_color: string;
  text_color: string;
  task_count: number;
  created_at: string;
  updated_at: string;
}

export function listSharedTaskLabels(accessToken: string, workspaceId: string): Promise<TaskLabel[]> {
  return request<TaskLabel[]>(`/v1/workspaces/${workspaceId}/task-labels`, {}, accessToken);
}

export function createSharedTaskLabel(accessToken: string, workspaceId: string, name: string, color: string): Promise<TaskLabel> {
  return request<TaskLabel>(`/v1/workspaces/${workspaceId}/task-labels`, { method: "POST", body: JSON.stringify({ name, color }) }, accessToken);
}

/** Renames a label and/or changes its colour. */
export function updateSharedTaskLabel(accessToken: string, labelId: string, name: string, color: string): Promise<TaskLabel> {
  return request<TaskLabel>(`/v1/task-labels/${labelId}`, { method: "PUT", body: JSON.stringify({ name, color }) }, accessToken);
}

/** Deletes a label (an administrator); it is taken off every task. */
export function deleteSharedTaskLabel(accessToken: string, labelId: string): Promise<void> {
  return request<void>(`/v1/task-labels/${labelId}`, { method: "DELETE" }, accessToken);
}

/** Merges `fromId` into `intoId` (an administrator): every task keeps a label, and `fromId` is gone. */
export function mergeSharedTaskLabels(accessToken: string, fromId: string, intoId: string): Promise<TaskLabel> {
  return request<TaskLabel>(`/v1/task-labels/${fromId}/merge`, { method: "POST", body: JSON.stringify({ into_label_id: intoId }) }, accessToken);
}

/** Sets the labels of a task: exactly these (ten at most). */
export function getSharedArtifactLabels(accessToken: string, artifactId: string): Promise<TaskLabel[]> {
  return request<TaskLabel[]>(`/v1/artifacts/${artifactId}/labels`, {}, accessToken);
}

export function setSharedArtifactLabels(accessToken: string, artifactId: string, labelIds: string[]): Promise<TaskLabel[]> {
  return request<TaskLabel[]>(`/v1/artifacts/${artifactId}/labels`, { method: "PUT", body: JSON.stringify({ label_ids: labelIds }) }, accessToken);
}

export function setSharedTaskLabels(accessToken: string, taskId: string, labelIds: string[]): Promise<TaskLabel[]> {
  return request<TaskLabel[]>(`/v1/tasks/${taskId}/labels`, { method: "PUT", body: JSON.stringify({ label_ids: labelIds }) }, accessToken);
}

/** A task with what its own page shows (V0.7.3); `ref` is its key (`T-12`), its number or its id. */
export interface TaskDetailView {
  task: CollaborationTask;
  checklist: TaskChecklistItem[];
  /** The task's address in the web app, which keeps naming it when its title changes. */
  path: string;
  watch: "watching" | "muted" | "default";
  comment_count: number;
  children: CollaborationTask[];
  /** What blocks this task and what it blocks, and in words why it is blocked (V0.7.9). */
  dependencies: TaskDependencies;
}

export interface TaskSummaryView { id: string; key: string; title: string; status: string }

export interface TaskDependencyView { id: string; blocker: TaskSummaryView; blocked: TaskSummaryView; created_at: string }

export interface TaskDependencies {
  blocked_by: TaskDependencyView[];
  blocks: TaskDependencyView[];
  explanation: string | null;
}

/** Says that `blockerId` blocks `blockedId`: name the other side from the task whose page it is. A loop or a task of another workspace is refused with the reason in words. */
export function addSharedTaskDependency(accessToken: string, taskId: string, side: { blockerId: string } | { blockedId: string }): Promise<TaskDependencyView> {
  const body = "blockerId" in side ? { blocker_task_id: side.blockerId } : { blocked_task_id: side.blockedId };
  return request<TaskDependencyView>(`/v1/tasks/${taskId}/dependencies`, { method: "POST", body: JSON.stringify(body) }, accessToken);
}

export function removeSharedTaskDependency(accessToken: string, dependencyId: string): Promise<void> {
  return request<void>(`/v1/task-dependencies/${dependencyId}`, { method: "DELETE" }, accessToken);
}

export function getSharedTaskDetail(accessToken: string, workspaceId: string, ref: string): Promise<TaskDetailView> {
  return request<TaskDetailView>(`/v1/workspaces/${workspaceId}/tasks/${encodeURIComponent(ref)}`, {}, accessToken);
}

/** What a refused save answers (`409`): the task as it is now and the change that was attempted (V0.7.6). */
export interface TaskConflictBody {
  current: CollaborationTask;
  attempted: {
    title: string;
    description: string;
    status: CollaborationTaskStatus;
    priority: CollaborationTaskPriority;
    assignee_user_id: string | null;
    artifact_id: string | null;
    due_at: string | null;
    /** The workflow state asked for (V0.11.429); absent from an older server. */
    state_id?: string | null;
  };
}

/** The conflict a refused task save carries, if this error is one. */
export function taskConflictOf(error: unknown): TaskConflictBody | null {
  const body = (error as { status?: number; body?: unknown } | null)?.body as Partial<TaskConflictBody> | undefined;
  if ((error as { status?: number } | null)?.status !== 409 || !body?.current || !body.attempted) return null;
  return { current: body.current, attempted: body.attempted };
}

export function deleteSharedCollaborationTask(accessToken: string, taskId: string): Promise<void> {
  return request<void>(`/v1/tasks/${taskId}`, { method: "DELETE" }, accessToken);
}

export function listSharedSavedSearches(accessToken: string, workspaceId: string): Promise<SavedSearch[]> { return request<SavedSearch[]>(`/v1/workspaces/${workspaceId}/saved-searches`, {}, accessToken); }

export function createSharedSavedSearch(accessToken: string, workspaceId: string, input: { name: string; query: string; artifactTypes: ArtifactType[]; languages: string[]; sourceIds: string[]; resultLimit: number }): Promise<SavedSearch> { return request<SavedSearch>(`/v1/workspaces/${workspaceId}/saved-searches`, { method: "POST", body: JSON.stringify({ name: input.name, query: input.query, artifact_types: input.artifactTypes, languages: input.languages, source_ids: input.sourceIds, result_limit: input.resultLimit }) }, accessToken); }

export function setSharedSavedSearchSharing(accessToken: string, searchId: string, shared: boolean): Promise<SavedSearch> {
  return request<SavedSearch>(`/v1/saved-searches/${searchId}/sharing`, { method: "PUT", body: JSON.stringify({ shared }) }, accessToken);
}

export function deleteSharedSavedSearch(accessToken: string, searchId: string): Promise<void> { return request<void>(`/v1/saved-searches/${searchId}`, { method: "DELETE" }, accessToken); }

export function listSharedTaskChecklist(accessToken: string, taskId: string): Promise<TaskChecklistItem[]> { return request<TaskChecklistItem[]>(`/v1/tasks/${taskId}/checklist`, {}, accessToken); }

export function createSharedTaskChecklistItem(accessToken: string, taskId: string, body: string): Promise<TaskChecklistItem> { return request<TaskChecklistItem>(`/v1/tasks/${taskId}/checklist`, { method: "POST", body: JSON.stringify({ body }) }, accessToken); }

export function toggleSharedTaskChecklistItem(accessToken: string, itemId: string, completed: boolean): Promise<TaskChecklistItem> { return request<TaskChecklistItem>(`/v1/task-checklist/${itemId}`, { method: "PUT", body: JSON.stringify({ completed }) }, accessToken); }

export function deleteSharedTaskChecklistItem(accessToken: string, itemId: string): Promise<void> { return request<void>(`/v1/task-checklist/${itemId}`, { method: "DELETE" }, accessToken); }

/** How often a recurring task is made: a kind (`daily`, `weekly` on a weekday 0 to 6 from Monday, `monthly` on a day 1 to 28), an interval and a start date. */
export interface RecurringScheduleView {
  kind: "daily" | "weekly" | "monthly";
  interval: number;
  weekday?: number | null;
  day_of_month?: number | null;
  /** `YYYY-MM-DD`; the first occurrence is on or after it. */
  start_date: string;
}

/** A task that is made again on a schedule (V0.7.16). A stopped schedule keeps its history. */
export interface RecurringTaskView {
  id: string;
  workspace_id: string;
  title: string;
  description: string;
  priority: CollaborationTaskPriority;
  assignee: SharedUser | null;
  project_id: string | null;
  due_after_days: number | null;
  schedule: RecurringScheduleView;
  /** `latest` makes the newest missed occurrence once; `skip` makes none. */
  missed_policy: "latest" | "skip";
  status: "active" | "paused" | "stopped";
  /** The next occurrence dates from today, so the schedule can be checked before it runs. */
  next_occurrences: string[];
  occurrences_made: number;
  stopped_at: string | null;
}

export interface RecurringTaskInput {
  title: string;
  description: string;
  priority: CollaborationTaskPriority;
  assigneeUserId?: string;
  dueAfterDays?: number;
  schedule: RecurringScheduleView;
  missedPolicy: "latest" | "skip";
  paused: boolean;
}

export function listSharedRecurringTasks(accessToken: string, workspaceId: string): Promise<RecurringTaskView[]> {
  return request<RecurringTaskView[]>(`/v1/workspaces/${workspaceId}/recurring-tasks`, {}, accessToken);
}

export function createSharedRecurringTask(accessToken: string, workspaceId: string, input: RecurringTaskInput): Promise<RecurringTaskView> {
  return request<RecurringTaskView>(`/v1/workspaces/${workspaceId}/recurring-tasks`, {
    method: "POST",
    body: JSON.stringify({
      title: input.title,
      description: input.description,
      priority: input.priority,
      assignee_user_id: input.assigneeUserId || null,
      due_after_days: input.dueAfterDays ?? null,
      schedule: input.schedule,
      missed_policy: input.missedPolicy,
      paused: input.paused,
    }),
  }, accessToken);
}

/** `pause` makes nothing and makes nothing up; `resume` starts again; `stop` ends it and keeps its history. */
export function actOnSharedRecurringTask(accessToken: string, recurringId: string, action: "pause" | "resume" | "stop"): Promise<RecurringTaskView> {
  const path = {
    pause: `/v1/recurring-tasks/${recurringId}/pause`,
    resume: `/v1/recurring-tasks/${recurringId}/resume`,
    stop: `/v1/recurring-tasks/${recurringId}/stop`,
  }[action];
  return request<RecurringTaskView>(path, { method: "POST" }, accessToken);
}

/** The tasks the list is showing (the same filters) as a CSV a spreadsheet opens safely: a cell that looks like a formula is kept as text. */
export async function exportSharedTasksCsv(accessToken: string, workspaceId: string, filters: TaskListFilters): Promise<Blob> {
  const params = new URLSearchParams();
  for (const [name, value] of Object.entries(filters)) if (value) params.set(name, value);
  const response = await authFetch(`${API_URL}/v1/workspaces/${workspaceId}/tasks/export.csv?${params.toString()}`, { headers: { Authorization: `Bearer ${accessToken}` } });
  if (!response.ok) {
    const payload = await response.json().catch(() => null) as { error?: { message?: string } } | null;
    throw new SharedApiError(response.status, payload?.error?.message ?? `The shared API returned ${response.status}.`);
  }
  return response.blob();
}

/** The fields of a task a CSV column can feed. */
export const CSV_TASK_FIELDS = ["title", "description", "status", "priority", "assignee", "due_at", "project", "labels", "external_id"] as const;
export type CsvTaskField = (typeof CSV_TASK_FIELDS)[number];

export interface CsvRowReportView {
  row: number;
  /** `valid`, `invalid`, `duplicate` or `created`. */
  outcome: string;
  title: string;
  problems: string[];
  task_key: string | null;
}

export interface CsvImportReportView {
  dry_run: boolean;
  committed: boolean;
  rows: number;
  valid: number;
  invalid: number;
  duplicates: number;
  created: number;
  mapping: Record<string, string>;
  unknown_assignees: string[];
  items: CsvRowReportView[];
  note: string;
}

/** Reads a CSV into tasks. `dryRun` (the default on the server) explains every row and writes nothing; with `skipInvalid` the valid rows are imported even when some are not. */
export function importSharedTasksCsv(accessToken: string, workspaceId: string, input: { csv: string; mapping: Partial<Record<CsvTaskField, string>>; dryRun: boolean; skipInvalid: boolean }): Promise<CsvImportReportView> {
  return request<CsvImportReportView>(`/v1/workspaces/${workspaceId}/tasks/import`, {
    method: "POST",
    body: JSON.stringify({ csv: input.csv, mapping: input.mapping, dry_run: input.dryRun, skip_invalid: input.skipInvalid }),
  }, accessToken);
}

/** The saved searches of a workspace the caller is told about. */
export function listSharedSearchAlerts(accessToken: string, workspaceId: string): Promise<string[]> { return request<string[]>(`/v1/workspaces/${workspaceId}/search-alerts`, {}, accessToken); }

export function setSharedSearchAlert(accessToken: string, searchId: string, on: boolean): Promise<void> { return request<void>(`/v1/saved-searches/${searchId}/alert`, { method: "PUT", body: JSON.stringify({ on }) }, accessToken); }
