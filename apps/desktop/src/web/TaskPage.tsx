import { type FormEvent, useEffect, useState } from "react";
import { ICON_SIZE } from "../components/ui/icon";
import { useConfirm } from "../components/ui/confirm-dialog";
import { deleteSharedCollaborationTask } from "../lib/sharedApi";
import { ActionMenu } from "../components/ui/action-menu";
import { PanelHeading } from "../components/ui/panel-heading";
import { SaveBar } from "../components/ui/save-bar";
import { PropertyList } from "../components/ui/property-list";
import { Button } from "../components/ui/button";
import { CopyButton } from "../components/ui/copy-button";
import { EmptyState } from "../components/ui/empty-state";
import { Field } from "../components/ui/field";
import { Input } from "../components/ui/input";
import { SkeletonDocument, SkeletonList } from "../components/ui/skeleton";
import { LinkSimpleIcon as LinkSimple, ListChecksIcon as ListChecks, TrashIcon as Trash } from "@phosphor-icons/react";
import { showToast } from "../components/ui/toast";
import { MentionTextarea } from "../components/MentionTextarea";
import { invalidateKeys, workspaceInvalidation, workspaceKeys } from "../lib/queryClient";
import { getSharedTaskDetail, taskConflictOf, updateSharedCollaborationTask, type TaskConflictBody, type TaskDetailView } from "../lib/sharedApi";
import { useServerState } from "../lib/useServerState";
import type { CollaborationTask, CollaborationTaskPriority, CollaborationTaskStatus, Organization, SharedSession, SharedWorkspace } from "../types";
import { TASK_COLUMNS } from "./constants";
import { apiMessage, formatTaskDueDate } from "./format";
import { SharedRecordLayout } from "./MemoryCardDetail";
import { TaskDiscussion } from "./TaskDiscussion";
import { TaskLabelPicker } from "./TaskLabels";
import { useWorkflow } from "./WorkflowStates";
import { TaskReferences } from "./TaskReferences";
import { TaskRelations } from "./TaskRelations";
import { useMembers } from "./workspace/data";

const PRIORITIES: Array<{ label: string; value: CollaborationTaskPriority }> = [
  { label: "Low", value: "low" }, { label: "Medium", value: "medium" }, { label: "High", value: "high" }, { label: "Urgent", value: "urgent" },
];
const UNASSIGNED = "__unassigned__";

/** What the form holds: the fields a person can change on the page. */
export interface TaskForm {
  title: string;
  description: string;
  status: CollaborationTaskStatus;
  /** The workflow state: a built-in id (the category) or a named state. */
  stateId: string;
  priority: CollaborationTaskPriority;
  assigneeId: string;
  /** `YYYY-MM-DD`, or empty. */
  dueDate: string;
}

export function formOf(task: CollaborationTask): TaskForm {
  return { title: task.title, description: task.description, status: task.status, stateId: task.state_id, priority: task.priority, assigneeId: task.assignee?.id ?? "", dueDate: task.due_at ? task.due_at.slice(0, 10) : "" };
}

/** The form a refused save attempted, in the form's own shape. */
export function formOfAttempt(attempted: TaskConflictBody["attempted"]): TaskForm {
  return { title: attempted.title, description: attempted.description, status: attempted.status, stateId: attempted.state_id || attempted.status, priority: attempted.priority, assigneeId: attempted.assignee_user_id ?? "", dueDate: attempted.due_at ? attempted.due_at.slice(0, 10) : "" };
}

const FIELD_LABELS: Record<keyof TaskForm, string> = { title: "Title", description: "Description", status: "Status", stateId: "State", priority: "Priority", assigneeId: "Assignee", dueDate: "Due date" };

/** The fields in which what a person tried to save differs from the task as it is now: only these are worth showing side by side. */
export function conflictingFields(attempt: TaskForm, current: TaskForm): Array<keyof TaskForm> {
  // The state is shown through the status it maps to; a named state with the same category is not a conflict of its own.
  return (Object.keys(FIELD_LABELS) as Array<keyof TaskForm>).filter((field) => field !== "stateId" && attempt[field] !== current[field]);
}

/** My change as text to copy, so nothing typed is lost whichever way the conflict is settled. */
export function attemptText(attempt: TaskForm, assigneeName: (id: string) => string): string {
  return [
    `Title: ${attempt.title}`,
    `Status: ${attempt.status}`,
    `Priority: ${attempt.priority}`,
    `Assignee: ${attempt.assigneeId ? assigneeName(attempt.assigneeId) : "Unassigned"}`,
    `Due date: ${attempt.dueDate || "none"}`,
    "Description:",
    attempt.description,
  ].join("\n");
}

/** A picked due date is sent as the day itself (V0.11.419), so reminders and overdue treat it as a date-only due date. */
export function dueAt(dueDate: string): string | undefined {
  return dueDate || undefined;
}

/**
 * A task on its own page, at its key (V0.11.9): `/spaces/<workspace>/tasks/T-12` opens the same task after a rename. Editing is
 * safe: the save carries the version that was read, and a save that lost to someone else's shows both versions side by side with
 * *Apply my change again* (on top of the task as it is now), *Keep the current task* and a copy of what was typed.
 */
export function SharedTaskPage({ accessToken, apiAvailable, onBack, onOpenArtifact, onOpenMemoryCard, organization, organizations, session, signOut, taskKey, workspace, workspaces }: {
  accessToken: string;
  apiAvailable: boolean | null;
  onBack: () => void;
  onOpenArtifact: (artifactId: string) => void;
  onOpenMemoryCard: (cardId: string) => void;
  organization?: Organization;
  organizations: Organization[];
  session: SharedSession;
  signOut: () => void;
  taskKey: string;
  workspace: SharedWorkspace;
  workspaces: SharedWorkspace[];
}) {
  const workspaceId = workspace.workspace.id;
  const canWrite = workspace.role !== "viewer";
  const [detail, , detailQuery] = useServerState<TaskDetailView | null>({
    key: workspaceKeys.taskDetail(workspaceId, taskKey),
    fetch: () => getSharedTaskDetail(accessToken, workspaceId, taskKey),
    initial: null,
  });
  const [members] = useMembers(accessToken, workspaceId, canWrite);
  const [states] = useWorkflow(accessToken, workspaceId);
  const stateOptions = states.length ? states.map((state) => ({ label: state.name, value: state.id })) : TASK_COLUMNS.map((column) => ({ label: column.label, value: column.status }));
  const task = detail?.task ?? null;
  const confirm = useConfirm();
  const [form, setForm] = useState<TaskForm | null>(null);
  // The task as it was when the form took its values: a save says it started from this one's version, so a task changed meanwhile is caught.
  const [base, setBase] = useState<CollaborationTask | null>(null);
  const [conflict, setConflict] = useState<TaskConflictBody | null>(null);
  const [busy, setBusy] = useState(false);

  // The form follows the task while it has not been edited: a change from elsewhere shows up, and one in progress is never replaced.
  const needsForm = form === null;
  useEffect(() => {
    if (!task || conflict) return;
    if (form === null || base === null || isUntouched(form, base)) {
      setForm(formOf(task));
      setBase(task);
    }
    // eslint-disable-next-line react-hooks/exhaustive-deps -- REACT-3: the form follows the task's version, not what is being typed
  }, [task?.id, task?.version, needsForm, Boolean(conflict)]);

  const assigneeName = (id: string) => members.find((member) => member.user.id === id)?.user.display_name ?? (task?.assignee?.id === id ? task.assignee.display_name : "a member");
  const memberOptions = [{ label: "Unassigned", value: UNASSIGNED }, ...members.map((member) => ({ label: member.user.display_name, value: member.user.id }))];
  if (task?.assignee && !members.some((member) => member.user.id === task.assignee!.id)) memberOptions.push({ label: task.assignee.display_name, value: task.assignee.id });

  async function refresh() {
    await invalidateKeys([...workspaceInvalidation.tasks(workspaceId), ...workspaceInvalidation.metrics(workspaceId)]);
  }

  async function save(values: TaskForm, version: number): Promise<boolean> {
    if (!task) return false;
    setBusy(true);
    try {
      await updateSharedCollaborationTask(accessToken, task.id, {
        title: values.title.trim(),
        description: values.description,
        status: values.status,
        stateId: values.stateId || undefined,
        priority: values.priority,
        assigneeUserId: values.assigneeId || undefined,
        artifactId: task.artifact_id ?? undefined,
        dueAt: dueAt(values.dueDate),
        expectedVersion: version,
      });
      setConflict(null);
      setBase(null);
      setForm(null);
      await refresh();
      showToast("success", "Saved.");
      return true;
    } catch (error) {
      const refused = taskConflictOf(error);
      if (refused) setConflict(refused);
      else showToast("error", apiMessage(error, "The task could not be saved."));
      return false;
    } finally {
      setBusy(false);
    }
  }

  /** The task's actions, in one menu of its header (V0.11.379). */
  async function copyLink() {
    try { await navigator.clipboard.writeText(window.location.href); showToast("success", "Link copied."); } catch { showToast("error", "The link could not be copied; copy it from the address bar."); }
  }

  async function removeTask() {
    if (!task || !(await confirm({ action: "Delete", danger: true, description: "Its comments, checklist and references go with it.", title: `Delete ${task.key} ${task.title}?` }))) return;
    try { await deleteSharedCollaborationTask(accessToken, task.id); showToast("success", "Task deleted."); onBack(); } catch (error) { showToast("error", apiMessage(error, "The task could not be deleted.")); }
  }

  function submit(event: FormEvent<HTMLFormElement>) {
    event.preventDefault();
    if (form && base && form.title.trim()) void save(form, base.version);
  }

  /** The person's change, on top of the task as it is now. */
  async function applyAgain() {
    if (!conflict) return;
    await save(formOfAttempt(conflict.attempted), conflict.current.version);
  }

  /** Drops the change and shows the task as it is now. */
  async function keepCurrent() {
    setConflict(null);
    setBase(null);
    setForm(null);
    await refresh();
  }

  const missing = (detailQuery.error as { status?: number } | null)?.status;
  if (!task && detailQuery.error) {
    return (
      <SharedRecordLayout accessToken={accessToken} activeSection="tasks" apiAvailable={apiAvailable} organization={organization} organizations={organizations} session={session} signOut={signOut} subtitle={workspace.workspace.name} title={taskKey} workspace={workspace} workspaces={workspaces}>
        <EmptyState
          action={<Button onClick={onBack} type="button" variant="secondary">Back to the tasks</Button>}
          description={apiMessage(detailQuery.error)}
          title={missing === 410 ? "This task was deleted" : missing === 404 ? "There is no such task" : "The task could not be opened"}
        />
      </SharedRecordLayout>
    );
  }

  const currentForm = conflict ? formOf(conflict.current) : null;
  const attemptForm = conflict ? formOfAttempt(conflict.attempted) : null;
  const differing = currentForm && attemptForm ? conflictingFields(attemptForm, currentForm) : [];
  const show = (values: TaskForm, field: keyof TaskForm) => {
    if (field === "assigneeId") return values.assigneeId ? assigneeName(values.assigneeId) : "Unassigned";
    if (field === "dueDate") return values.dueDate ? formatTaskDueDate(values.dueDate) : "None";
    if (field === "description") return values.description || "Empty";
    return values[field] || "Empty";
  };

  return (
    <SharedRecordLayout accessToken={accessToken} activeSection="tasks" apiAvailable={apiAvailable} organization={organization} organizations={organizations} session={session} signOut={signOut} subtitle={task ? `${task.key} · ${task.state_name} · ${workspace.workspace.name}` : "Loading the task…"} title={task ? `${task.key} ${task.title}` : taskKey} workspace={workspace} workspaces={workspaces} actions={task ? <ActionMenu items={[
        { icon: <LinkSimple size={ICON_SIZE.sm} />, label: "Copy link", onSelect: () => void copyLink() },
        ...(canWrite ? [{ destructive: true, icon: <Trash size={ICON_SIZE.sm} />, label: "Delete task", onSelect: () => void removeTask() }] : []),
      ]} label={`Actions for ${task.key}`} /> : null} aside={<>
        {/* Every property changes from here; the change is saved with the bar at the foot (V0.11.378). */}
        {task && form ? <section className="shared-record-panel"><PanelHeading icon={ListChecks} level={3} title="Properties" />
          <PropertyList items={[
            { disabled: !canWrite, label: "State", onChange: (value) => setForm({ ...form, stateId: value, status: (states.find((state) => state.id === value)?.category ?? value) as CollaborationTaskStatus }), options: stateOptions, selected: form.stateId, value: canWrite ? undefined : task.state_name },
            { disabled: !canWrite, label: "Priority", onChange: (value) => setForm({ ...form, priority: value as CollaborationTaskPriority }), options: PRIORITIES, selected: form.priority },
            { disabled: !canWrite, label: "Assignee", onChange: (value) => setForm({ ...form, assigneeId: value === UNASSIGNED ? "" : value }), options: memberOptions, selected: form.assigneeId || UNASSIGNED },
            { label: "Due date", value: canWrite ? <Input aria-label="Due date" onChange={(event) => setForm({ ...form, dueDate: event.target.value })} type="date" value={form.dueDate} /> : task.due_at ? formatTaskDueDate(task.due_at) : "None" },
            ...(detail ? [{ label: "Checklist", value: detail.checklist.length ? `${detail.checklist.filter((item) => item.completed_at).length} of ${detail.checklist.length}` : "None" }] : []),
          ]} />
            <p className="shared-muted-copy">
              {task.project_name ? `Project: ${task.project_name}. ` : ""}
              {task.parent_key ? `Sub-task of ${task.parent_key}. ` : ""}
              
              {task.open_blocker_count > 0 ? `Blocked by ${task.open_blocker_count} open ${task.open_blocker_count === 1 ? "task" : "tasks"}. ` : ""}
              {task.artifact_id ? <Button onClick={() => onOpenArtifact(task.artifact_id!)} type="button" variant="secondary">Open the evidence</Button> : null}
            </p>
          </section> : !task ? <SkeletonList label="Loading the task" rows={4} /> : null}
  {task ? <TaskLabelPicker accessToken={accessToken} canWrite={canWrite} current={task.labels} taskId={task.id} workspaceId={workspaceId} /> : null}
  {task && detail ? <TaskRelations accessToken={accessToken} canWrite={canWrite} dependencies={detail.dependencies} parentKey={task.parent_key} task={task} workspaceId={workspaceId}>{detail.children}</TaskRelations> : null}
  {task ? <TaskReferences accessToken={accessToken} canWrite={canWrite} onOpenArtifact={onOpenArtifact} onOpenMemoryCard={onOpenMemoryCard} taskId={task.id} workspaceId={workspaceId} /> : null}
      </>}>
      {!task ? <SkeletonDocument label="Loading the task text" /> : null}
      {conflict && currentForm && attemptForm ? (
        <section aria-live="polite" className="shared-record-panel shared-review-panel" role="alert">
          <h2>Someone else changed this task</h2>
          <p className="shared-muted-copy">Your change was not saved, so nothing of theirs was overwritten. Here is your change beside the task as it is now.</p>
          <table className="shared-task-conflict">
            <thead><tr><th scope="col">Field</th><th scope="col">Your change</th><th scope="col">The task now</th></tr></thead>
            <tbody>{differing.map((field) => (
              <tr key={field}><th scope="row">{FIELD_LABELS[field]}</th><td>{show(attemptForm, field)}</td><td>{show(currentForm, field)}</td></tr>
            ))}</tbody>
          </table>
          <div className="shared-detail-actions">
            <Button busy={busy} onClick={() => void applyAgain()} type="button" variant="main">Apply my change again</Button>
            <Button disabled={busy} onClick={() => void keepCurrent()} type="button" variant="secondary">Keep the current task</Button>
            <CopyButton label="Copy my change" text="Copy my change" value={attemptText(attemptForm, assigneeName)} />
          </div>
        </section>
      ) : null}
      {task && form ? (
        <section className="shared-record-panel">
          <h2>Task</h2>
          {canWrite ? (
            <form className="shared-record-edit-form" id="task-form" onSubmit={submit}>
              <Field label="Title" required><Input disabled={busy} onChange={(event) => setForm({ ...form, title: event.target.value })} value={form.title} /></Field>
              <Field label="Description"><MentionTextarea accessToken={accessToken} onValueChange={(value) => setForm({ ...form, description: value })} value={form.description} workspaceId={workspaceId} /></Field>
            </form>
          ) : (
            <p>{task.description || <span className="shared-muted-copy">No description.</span>}</p>
          )}
        </section>
      ) : null}
      {task ? <TaskDiscussion accessToken={accessToken} canModerate={workspace.role === "owner" || workspace.role === "admin"} canWrite={canWrite} task={{ id: task.id, key: task.key }} userId={session.user.id} workspaceId={workspaceId} /> : null}
      {task && detail && detail.checklist.length ? (
        <section className="shared-record-panel">
          <h2>Checklist</h2>
          <ul>{detail.checklist.map((item) => <li key={item.id}>{item.completed_at ? "Done: " : "To do: "}{item.body}</li>)}</ul>
        </section>
      ) : null}
      {task && form && base && canWrite && !conflict ? <SaveBar busy={busy} changes={isUntouched(form, base) ? 0 : (Object.keys(FIELD_LABELS) as Array<keyof TaskForm>).filter((field) => field !== "status" && form[field] !== formOf(base)[field]).length} disabled={!form.title.trim()} onDiscard={() => { setForm(formOf(task)); setBase(task); }} onSave={() => void save(form, base.version)} /> : null}
    </SharedRecordLayout>
  );
}

/** Whether the form still holds exactly what the task it was filled from held: nothing has been edited. */
export function isUntouched(form: TaskForm, base: CollaborationTask): boolean {
  const original = formOf(base);
  return (Object.keys(original) as Array<keyof TaskForm>).every((field) => form[field] === original[field]);
}
