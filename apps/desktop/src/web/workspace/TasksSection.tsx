import { type FormEvent, useEffect, useState } from "react";
import { SkeletonList } from "../../components/ui/skeleton";
import { ValueMenu } from "../../components/ui/property-list";
import { SegmentedControl } from "../../components/ui/segmented-control";
import { FilterChips, FilterMenu } from "../../components/ui/filter-menu";
import { Toolbar } from "../../components/ui/toolbar";
import { ListChecks as Checklist, FileText, Funnel as Filter, Plus, MagnifyingGlass as Search, Trash } from "@phosphor-icons/react";
import { createSharedCollaborationTask, createSharedTaskChecklistItem, deleteSharedCollaborationTask, getSharedWorkspaceMetrics, listSharedTaskChecklist, toggleSharedTaskChecklistItem, updateSharedCollaborationTask } from "../../lib/sharedApi";
import { type CollaborationTask, type CollaborationTaskPriority, type CollaborationTaskStatus, type TaskChecklistItem } from "../../types";
import { Button } from "../../components/ui/button";
import { PanelHeading } from "../../components/ui/panel-heading";
import { Checkbox } from "../../components/ui/checkbox";
import { EmptyState } from "../../components/ui/empty-state";
import { DEFAULT_PAGE_SIZE, Pagination } from "../../components/ui/pagination";
import { Field } from "../../components/ui/field";
import { IconButton } from "../../components/ui/icon-button";
import { Combobox } from "../../components/ui/combobox";
import { useConfirm } from "../../components/ui/confirm-dialog";
import { Dropdown } from "../../components/ui/dropdown";
import { Input } from "../../components/ui/input";
import { SearchField } from "../../components/ui/search-field";
import { MentionTextarea } from "../../components/MentionTextarea";
import { TASK_COLUMNS } from "../constants";
import { apiMessage, formatTaskDueDate, isTaskOverdue } from "../format";
import { useAsyncAction } from "../../lib/useAsyncAction";
import { useArtifactPicker, useMembers, useMetrics, useTaskPage, useTaskViews } from "./data";
import { TaskViewsBar } from "./TaskViewsBar";
import { LabelChip, TaskLabelManager, useTaskLabels } from "../TaskLabels";
import { WorkflowStates } from "../WorkflowStates";
import { TaskBoard } from "../TaskBoard";
import { TaskBulkBar } from "../TaskBulkBar";
import { RecurringTasks } from "../RecurringTasks";
import { TaskCsv } from "../TaskCsv";
import { navigate, taskPath } from "../router";
import { currentTaskQuery } from "./taskViews";
import { invalidateKeys, queryClient, workspaceInvalidation, workspaceKeys } from "../../lib/queryClient";
import { type WorkspacePage, sectionState } from "./page";
import { ICON_SIZE } from "../../components/ui/icon";
import { useOptimisticAction } from "../../lib/useOptimisticAction";

const TASK_STATUS_FILTERS = ["all", "open", "in_progress", "blocked", "done"] as const;
const TASK_PRIORITY_FILTERS = ["all", "urgent", "high", "medium", "low"] as const;
const TASK_SORTS = ["priority", "due", "updated", "number"] as const;

export function TasksSection({ page }: { page: WorkspacePage }) {
  const { accessToken, workspace, workspaceId, session, canWrite, canManageMembers, onOpenArtifact } = page;
  const { isBusy: isSubmitting, run } = useAsyncAction();
  const useS = sectionState(page.store, "tasks");
  const confirm = useConfirm();
  const [taskChecklists, setTaskChecklists] = useS<Record<string, TaskChecklistItem[]>>("taskChecklists", {});
  const [expandedTaskId, setExpandedTaskId] = useS<string | null>("expandedTaskId", null);
  const [checklistBody, setChecklistBody] = useS("checklistBody", "");
  // The filters and the page are kept in the address (V0.11.7), so a reload or a shared link shows the same page of the same tasks.
  const urlParams = new URLSearchParams(window.location.search);
  const fromUrl = (name: string, allowed: readonly string[], fallback: string) => (allowed.includes(urlParams.get(name) ?? "") ? urlParams.get(name)! : fallback);
  const [taskQuery, setTaskQuery] = useS("taskQuery", urlParams.get("q") ?? "");
  const [taskStatusFilter, setTaskStatusFilter] = useS("taskStatusFilter", fromUrl("status", TASK_STATUS_FILTERS, "all"));
  const [taskPriorityFilter, setTaskPriorityFilter] = useS("taskPriorityFilter", fromUrl("priority", TASK_PRIORITY_FILTERS, "all"));
  const [taskAssigneeFilter, setTaskAssigneeFilter] = useS("taskAssigneeFilter", urlParams.get("assignee") || "all");
  const [taskSort, setTaskSort] = useS("taskSort", fromUrl("sort", TASK_SORTS, "priority"));
  const [taskLabelFilter, setTaskLabelFilter] = useS("taskLabelFilter", urlParams.get("label") || "all");
  const [taskLayout, setTaskLayout] = useS<"list" | "board">("taskLayout", urlParams.get("layout") === "board" ? "board" : "list");
  const [selectedTaskIds, setSelectedTaskIds] = useState<string[]>([]);
  const [taskViewId, setTaskViewId] = useS<string | null>("taskViewId", urlParams.get("view"));
  const [taskPageIndex, setTaskPageIndex] = useS("taskPageIndex", Math.max(0, (Number.parseInt(urlParams.get("page") ?? "1", 10) || 1) - 1));
  // The words are sent when typing pauses, not at each key.
  const [appliedQuery, setAppliedQuery] = useState(taskQuery.trim());
  useEffect(() => {
    const timer = window.setTimeout(() => {
      const next = taskQuery.trim();
      setAppliedQuery((current) => {
        if (next !== current) setTaskPageIndex(0);
        return next;
      });
    }, 300);
    return () => window.clearTimeout(timer);
  }, [taskQuery, setTaskPageIndex]);
  useEffect(() => {
    const url = new URL(window.location.href);
    for (const key of ["q", "status", "priority", "assignee", "label", "sort", "page", "view", "layout"]) url.searchParams.delete(key);
    if (taskViewId) url.searchParams.set("view", taskViewId);
    if (taskLabelFilter !== "all") url.searchParams.set("label", taskLabelFilter);
    if (taskLayout === "board") url.searchParams.set("layout", "board");
    if (appliedQuery) url.searchParams.set("q", appliedQuery);
    if (taskStatusFilter !== "all") url.searchParams.set("status", taskStatusFilter);
    if (taskPriorityFilter !== "all") url.searchParams.set("priority", taskPriorityFilter);
    if (taskAssigneeFilter !== "all") url.searchParams.set("assignee", taskAssigneeFilter);
    if (taskSort !== "priority") url.searchParams.set("sort", taskSort);
    if (taskPageIndex > 0) url.searchParams.set("page", String(taskPageIndex + 1));
    window.history.replaceState(window.history.state, "", url);
  }, [appliedQuery, taskStatusFilter, taskPriorityFilter, taskAssigneeFilter, taskSort, taskPageIndex, taskViewId, taskLabelFilter, taskLayout]);
  const hasFilters = Boolean(taskViewId) || taskLabelFilter !== "all" || Boolean(appliedQuery) || taskStatusFilter !== "all" || taskPriorityFilter !== "all" || taskAssigneeFilter !== "all";
  const clearFilters = () => { setTaskQuery(""); setAppliedQuery(""); setTaskStatusFilter("all"); setTaskPriorityFilter("all"); setTaskAssigneeFilter("all"); setTaskLabelFilter("all"); setTaskSort("priority"); setTaskViewId(null); setTaskPageIndex(0); };
  /** Picking a view starts from its own filters: the controls go back to unset, and any one set afterwards narrows it. */
  const pickView = (viewId: string | null) => { setTaskQuery(""); setAppliedQuery(""); setTaskStatusFilter("all"); setTaskPriorityFilter("all"); setTaskAssigneeFilter("all"); setTaskLabelFilter("all"); setTaskSort("priority"); setTaskViewId(viewId); setTaskPageIndex(0); };
  const [taskTitle, setTaskTitle] = useS("taskTitle", "");
  const [taskDescription, setTaskDescription] = useS("taskDescription", "");
  const [taskPriority, setTaskPriority] = useS<CollaborationTaskPriority>("taskPriority", "medium");
  const [taskAssigneeId, setTaskAssigneeId] = useS("taskAssigneeId", "");
  const [taskArtifactId, setTaskArtifactId] = useS("taskArtifactId", "");
  const [taskDueDate, setTaskDueDate] = useS("taskDueDate", "");
  const picker = useArtifactPicker(accessToken, workspaceId);
  const [members] = useMembers(accessToken, workspaceId, canWrite);
  // One page at a time from the server, which filters and sorts (V0.7.12): a workspace of thousands of tasks downloads one page.
  const taskFilters = {
    q: appliedQuery,
    status: taskStatusFilter === "all" ? "" : taskStatusFilter,
    priority: taskPriorityFilter === "all" ? "" : taskPriorityFilter,
    assignee: taskAssigneeFilter === "all" ? "" : taskAssigneeFilter,
    sort: taskSort === "priority" && taskViewId ? "" : taskSort,
    view: taskViewId ?? "",
    label: taskLabelFilter === "all" ? "" : taskLabelFilter,
  };
  const [taskPage, , tasksQuery] = useTaskPage(accessToken, workspaceId, taskFilters, taskPageIndex);
  const [workspaceLabels] = useTaskLabels(accessToken, workspaceId);
  // The filters behind *Filters* that are on, each a chip that turns it off.
  const taskMenuFilters = [
    ...(taskPriorityFilter !== "all" ? [{ key: "priority", label: `Priority: ${taskPriorityFilter}`, onRemove: () => { setTaskPriorityFilter("all"); setTaskPageIndex(0); } }] : []),
    ...(taskLabelFilter !== "all" ? [{ key: "label", label: `Label: ${workspaceLabels.find((label) => label.id === taskLabelFilter)?.name ?? "a label"}`, onRemove: () => { setTaskLabelFilter("all"); setTaskPageIndex(0); } }] : []),
  ];
  const [taskViews] = useTaskViews(accessToken, workspaceId);
  const memberName = (userId: string) => members.find((member) => member.user.id === userId)?.user.display_name ?? "a member";
  const activeView = taskViews.find((view) => view.id === taskViewId);
  const viewQuery = currentTaskQuery(activeView, { q: appliedQuery, status: taskStatusFilter, priority: taskPriorityFilter, assignee: taskAssigneeFilter, sort: taskSort });
  const [, setWorkspaceMetrics] = useMetrics(accessToken, workspaceId);
  const tasks = taskPage.tasks;
  const refreshTasks = () => invalidateKeys(workspaceInvalidation.tasks(workspaceId));
  const optimistic = useOptimisticAction();
  async function addTask(event: FormEvent<HTMLFormElement>) {
    event.preventDefault();
    await run(async () => {
      await createSharedCollaborationTask(accessToken, workspace.workspace.id, {
        title: taskTitle,
        description: taskDescription,
        status: "open",
        priority: taskPriority,
        assigneeUserId: taskAssigneeId || undefined,
        artifactId: taskArtifactId || undefined,
        dueAt: taskDueDate || undefined,
      });
      setTaskTitle(""); setTaskDescription(""); setTaskPriority("medium"); setTaskAssigneeId(""); setTaskArtifactId(""); setTaskDueDate("");
      await refreshTasks();
      setWorkspaceMetrics(await getSharedWorkspaceMetrics(accessToken, workspace.workspace.id));
    }, { success: "Task created." });
  }

  async function reviseTask(task: CollaborationTask, changes: { status?: CollaborationTaskStatus; priority?: CollaborationTaskPriority; assigneeUserId?: string | null }) {
    const shown: Partial<CollaborationTask> = {};
    if (changes.status) Object.assign(shown, { status: changes.status, state_name: TASK_COLUMNS.find((column) => column.status === changes.status)?.label ?? task.state_name });
    if (changes.priority) shown.priority = changes.priority;
    if (changes.assigneeUserId !== undefined) shown.assignee = members.find((member) => member.user.id === changes.assigneeUserId)?.user ?? null;
    const result = await optimistic({
      apply: () => showTask(task.id, shown),
      rollback: () => showTask(task.id, { status: task.status, state_name: task.state_name, priority: task.priority, assignee: task.assignee }),
      send: () => updateSharedCollaborationTask(accessToken, task.id, {
        title: task.title,
        description: task.description,
        status: changes.status ?? task.status,
        priority: changes.priority ?? task.priority,
        assigneeUserId: changes.assigneeUserId === null ? undefined : changes.assigneeUserId ?? task.assignee?.id,
        artifactId: task.artifact_id ?? undefined,
        dueAt: task.due_at ?? undefined,
        // The version the list holds: a save over a colleague's newer change is refused with 409 (V0.11.428).
        expectedVersion: task.version,
      }),
      failure: "That task could not be changed.",
      cancel: workspaceInvalidation.tasks(workspaceId),
    });
    if (!result.ok) return;
    await refreshTasks();
    setWorkspaceMetrics(await getSharedWorkspaceMetrics(accessToken, workspace.workspace.id));
  }

  /** Changes one task in every page of tasks held, before the server answers. */
  function showTask(taskId: string, changes: Partial<CollaborationTask>) {
    queryClient.setQueriesData<{ tasks?: CollaborationTask[] }>({ queryKey: workspaceKeys.tasks(workspaceId) }, (data) => (
      data && Array.isArray(data.tasks) ? { ...data, tasks: data.tasks.map((entry) => entry.id === taskId ? { ...entry, ...changes } : entry) } : data
    ));
  }

  async function removeTask(task: CollaborationTask) {
    if (!(await confirm({ action: "Delete", danger: true, title: `Delete “${task.title}”?` }))) return;
    await run(async () => {
      await deleteSharedCollaborationTask(accessToken, task.id);
      await refreshTasks();
      setWorkspaceMetrics(await getSharedWorkspaceMetrics(accessToken, workspace.workspace.id));
    }, { success: "Task deleted." });
  }

  async function toggleTaskChecklist(task: CollaborationTask) {
    if (expandedTaskId === task.id) { setExpandedTaskId(null); return; }
    await run(async () => {
      const checklist = await listSharedTaskChecklist(accessToken, task.id);
      setTaskChecklists((current) => ({ ...current, [task.id]: checklist }));
      setExpandedTaskId(task.id);
    });
  }

  async function addChecklistItem(task: CollaborationTask, event: FormEvent<HTMLFormElement>) {
    event.preventDefault();
    await run(async () => {
      const item = await createSharedTaskChecklistItem(accessToken, task.id, checklistBody);
      setTaskChecklists((current) => ({ ...current, [task.id]: [...(current[task.id] ?? []), item] }));
      setChecklistBody("");
    }, { success: "Checklist item added." });
  }

  async function toggleChecklistItem(item: TaskChecklistItem) {
    const show = (next: TaskChecklistItem) => setTaskChecklists((current) => ({ ...current, [next.task_id]: (current[next.task_id] ?? []).map((entry) => entry.id === next.id ? next : entry) }));
    const result = await optimistic({
      apply: () => show({ ...item, completed_at: item.completed_at ? null : new Date().toISOString() }),
      rollback: () => show(item),
      send: () => toggleSharedTaskChecklistItem(accessToken, item.id, !item.completed_at),
      failure: "That step could not be changed.",
    });
    if (result.ok) show(result.value);
  }

  return (
            <div className="shared-task-workspace">
              <PanelHeading description={<>{taskPage.total} {taskPage.total === 1 ? "task" : "tasks"}{hasFilters ? " match" : ""}</>} icon={Checklist} title="Tasks" />
              <TaskLabelManager accessToken={accessToken} canWrite={canWrite} isAdmin={page.isWorkspaceAdmin} workspaceId={workspaceId} />
              {page.isWorkspaceAdmin ? <WorkflowStates accessToken={accessToken} workspaceId={workspaceId} /> : null}
              <RecurringTasks accessToken={accessToken} canWrite={canWrite} members={members} workspaceId={workspaceId} />
              <TaskCsv accessToken={accessToken} canWrite={canWrite} filters={taskFilters} workspaceId={workspaceId} />
              <TaskViewsBar accessToken={accessToken} activeViewId={activeView?.id ?? null} currentQuery={viewQuery} memberName={memberName} onPick={pickView} userId={session.user.id} views={taskViews} workspaceId={workspaceId} />
              {/* Search, status and assignee in the toolbar; priority, label and order behind Filters; the view switch at the end (V0.11.360). */}
              {taskLayout === "list" && canWrite && selectedTaskIds.length ? null : <><Toolbar end={<SegmentedControl aria-label="Show tasks as" onValueChange={(value) => setTaskLayout(value)} options={[{ label: "List", value: "list" as const }, { label: "Board", value: "board" as const }]} value={taskLayout} />} label="Task filters" search={<SearchField aria-label="Search tasks" data-list-search onValueChange={setTaskQuery} placeholder="Search tasks by title" value={taskQuery} />}>
                <Dropdown aria-label="Filter tasks by status" onValueChange={(value) => { setTaskStatusFilter(value); setTaskPageIndex(0); }} options={[{ label: "Any status", value: "all" }, ...TASK_COLUMNS.map((column) => ({ label: column.label, value: column.status }))]} value={taskStatusFilter} />
                <Dropdown aria-label="Filter tasks by assignee" onValueChange={(value) => { setTaskAssigneeFilter(value); setTaskPageIndex(0); }} options={[{ label: "Everyone", value: "all" }, { label: "Assigned to me", value: "me" }, { label: "Unassigned", value: "none" }, ...members.map((member) => ({ label: member.user.display_name, value: member.user.id }))]} value={taskAssigneeFilter} />
                <FilterMenu active={taskMenuFilters}>
                  <Field label="Priority">{(control) => <Dropdown id={control.id} aria-label="Filter tasks by priority" onValueChange={(value) => { setTaskPriorityFilter(value); setTaskPageIndex(0); }} options={[{ label: "Any priority", value: "all" }, { label: "Urgent", value: "urgent" }, { label: "High", value: "high" }, { label: "Medium", value: "medium" }, { label: "Low", value: "low" }]} value={taskPriorityFilter} />}</Field>
                  {workspaceLabels.length ? <Field label="Label">{(control) => <Dropdown id={control.id} aria-label="Filter tasks by label" onValueChange={(value) => { setTaskLabelFilter(value); setTaskPageIndex(0); }} options={[{ label: "Any label", value: "all" }, ...workspaceLabels.map((label) => ({ label: label.name, value: label.id }))]} value={taskLabelFilter} />}</Field> : null}
                  <Field label="Order">{(control) => <Dropdown id={control.id} aria-label="Sort tasks" onValueChange={(value) => { setTaskSort(value); setTaskPageIndex(0); }} options={[{ label: "Priority first", value: "priority" }, { label: "Due soonest", value: "due" }, { label: "Recently updated", value: "updated" }, { label: "Task number", value: "number" }]} value={taskSort} />}</Field>
                </FilterMenu>
              </Toolbar>
              <FilterChips active={taskMenuFilters} onClearAll={() => { setTaskPriorityFilter("all"); setTaskLabelFilter("all"); setTaskPageIndex(0); }} /></>}
              {tasksQuery?.isLoading ? <SkeletonList label="Loading action items" /> : null}{tasksQuery?.error ? <EmptyState action={<Button onClick={() => void tasksQuery.refetch()} type="button" variant="secondary">Try again</Button>} description={apiMessage(tasksQuery.error)} title="Action items could not be loaded" /> : null}{canWrite ? <form className="shared-task-create" data-list-new onSubmit={addTask}><div className="shared-task-create-heading"><div><Plus size={ICON_SIZE.md} /><div><strong>Create an action item</strong><span>Assign work and tie it back to the evidence that prompted it.</span></div></div></div><Field label="Title" required><Input onChange={(event) => setTaskTitle(event.target.value)} placeholder="What needs to happen?" value={taskTitle} /></Field><Field label="Description"><MentionTextarea accessToken={accessToken} onValueChange={setTaskDescription} placeholder="Context, acceptance criteria, next steps, or type @ to mention a teammate" value={taskDescription} workspaceId={workspaceId} /></Field><div className="shared-task-create-fields"><Field label="Priority">{(control) => <Dropdown id={control.id} onValueChange={(value) => setTaskPriority(value as CollaborationTaskPriority)} options={[{ label: "Low priority", value: "low" }, { label: "Medium priority", value: "medium" }, { label: "High priority", value: "high" }, { label: "Urgent", value: "urgent" }]} value={taskPriority} />}</Field><Field label="Assignee">{(control) => <Dropdown id={control.id} onValueChange={(value) => setTaskAssigneeId(value === "__unassigned__" ? "" : value)} options={[{ label: "Unassigned", value: "__unassigned__" }, ...members.map((member) => ({ label: member.user.display_name, value: member.user.id }))]} value={taskAssigneeId || "__unassigned__"} />}</Field><Field label="Related evidence">{(control) => <Combobox aria-label="Related evidence" emptyLabel="No file matches" id={control.id} noneLabel="No evidence link" onSearch={picker.search} onValueChange={setTaskArtifactId} options={picker.files.map((artifact) => ({ label: artifact.title, value: artifact.id }))} value={taskArtifactId} />}</Field><Field label="Due date"><Input onChange={(event) => setTaskDueDate(event.target.value)} type="date" value={taskDueDate} /></Field></div><Button busy={isSubmitting} type="submit" variant="main">Create task</Button></form> : null}
              {taskLayout === "list" && canWrite ? <TaskBulkBar accessToken={accessToken} members={members} onSelection={setSelectedTaskIds} selected={selectedTaskIds} tasks={tasks} workspaceId={workspaceId} /> : null}
              {taskLayout === "board" ? <TaskBoard accessToken={accessToken} canWrite={canWrite} filters={taskFilters} workspaceId={workspaceId} /> : tasks.length ? <div className="shared-task-list">{tasks.map((task) => <article className={`shared-task-card priority-${task.priority}${isTaskOverdue(task) ? " overdue" : ""}`} key={task.id}><div className="shared-task-card-heading">{canWrite ? <Checkbox checked={selectedTaskIds.includes(task.id)} label={`Select ${task.key}`} onCheckedChange={(checked) => setSelectedTaskIds((current) => checked ? [...current, task.id] : current.filter((id) => id !== task.id))} /> : null}<span>{task.key} · {task.priority}</span>{task.due_at ? <time dateTime={task.due_at}>{formatTaskDueDate(task.due_at)}</time> : null}</div><h4><a className="shared-task-link" href={taskPath(workspaceId, task.key)} onClick={(event) => { if (event.button === 0 && !event.metaKey && !event.ctrlKey && !event.shiftKey) { event.preventDefault(); navigate(taskPath(workspaceId, task.key)); } }}>{task.title}</a></h4>{task.description ? <p>{task.description}</p> : null}<div className="shared-task-context"><span>{task.state_name}</span><span>{task.assignee?.display_name ?? "Unassigned"}</span>{task.project_name ? <span>{task.project_name}</span> : null}{task.labels.map((label) => <LabelChip key={label.id} label={label} />)}{task.open_blocker_count > 0 ? <span>Blocked by {task.open_blocker_count}</span> : null}{task.child_count > 0 ? <span>{task.open_child_count} of {task.child_count} sub-tasks open</span> : null}{task.artifact_id ? <Button onClick={() => onOpenArtifact(task.artifact_id!)} variant="secondary"><FileText size={ICON_SIZE.sm} /> Evidence</Button> : null}</div>{canWrite ? <div className="shared-task-controls"><ValueMenu className="shared-task-value" label={`Status of ${task.title}`} onChange={(value) => void reviseTask(task, { status: value as CollaborationTaskStatus })} options={TASK_COLUMNS.map((option) => ({ label: option.label, value: option.status }))} selected={task.status} /><ValueMenu className="shared-task-value" label={`Assignee of ${task.title}`} onChange={(value) => void reviseTask(task, { assigneeUserId: value === "__unassigned__" ? null : value })} options={[{ label: "Unassigned", value: "__unassigned__" }, ...members.map((member) => ({ label: member.user.display_name, value: member.user.id }))]} selected={task.assignee?.id ?? "__unassigned__"} /><ValueMenu className="shared-task-value" label={`Priority of ${task.title}`} onChange={(value) => void reviseTask(task, { priority: value as CollaborationTaskPriority })} options={[{ label: "Low", value: "low" }, { label: "Medium", value: "medium" }, { label: "High", value: "high" }, { label: "Urgent", value: "urgent" }]} selected={task.priority} />{task.created_by.id === session.user.id || workspace.role === "owner" || workspace.role === "admin" ? <IconButton disabled={isSubmitting} label={`Delete ${task.title}`} onClick={() => void removeTask(task)}><Trash size={ICON_SIZE.sm} /></IconButton> : null}</div> : null}</article>)}</div> : tasksQuery?.isLoading ? null : <EmptyState action={hasFilters ? <Button onClick={clearFilters} type="button" variant="secondary">Clear filters</Button> : null} description={hasFilters ? "Adjust the search or the filters to see more tasks." : "Create an action item to assign the next step."} icon={<Checklist size={25} />} title={hasFilters ? "No tasks match" : "No action items yet"} />}
              {taskLayout === "list" ? <Pagination onPageChange={setTaskPageIndex} page={taskPageIndex} pageSize={DEFAULT_PAGE_SIZE} total={taskPage.total} /> : null}
              {expandedTaskId ? (() => { const task = tasks.find((entry) => entry.id === expandedTaskId); return task ? <section className="shared-task-checklist-panel"><PanelHeading actions={<Button onClick={() => setExpandedTaskId(null)} variant="secondary">Close</Button>} icon={Checklist} level={3} title={<>{task.title} checklist</>} />{(taskChecklists[task.id] ?? []).length ? <div className="shared-task-checklist-list">{(taskChecklists[task.id] ?? []).map((item) => <Checkbox checked={Boolean(item.completed_at)} disabled={!canWrite || isSubmitting} key={item.id} label={item.body} onCheckedChange={() => void toggleChecklistItem(item)} />)}</div> : <EmptyState description="Break the work into clear, checkable outcomes." title="No steps yet" />}{canWrite ? <form className="shared-task-checklist-form" onSubmit={(event) => void addChecklistItem(task, event)}><Field label="New checklist step" required><Input onChange={(event) => setChecklistBody(event.target.value)} placeholder="Add a completion step" value={checklistBody} /></Field><Button busy={isSubmitting} type="submit" variant="secondary">Add step</Button></form> : null}</section> : null; })() : null}
              <div className="shared-task-checklist-select"><Combobox aria-label="Open a task checklist" emptyLabel="No task matches" onValueChange={(value) => { const task = tasks.find((entry) => entry.id === value); if (task) void toggleTaskChecklist(task); }} options={tasks.map((task) => ({ label: task.title, value: task.id }))} placeholder="Open task checklist" value={expandedTaskId ?? ""} /></div>
            </div>
  );
}
