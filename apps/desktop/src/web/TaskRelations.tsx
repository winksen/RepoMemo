import { TreeStructureIcon as TreeStructure } from "@phosphor-icons/react";
import { type FormEvent, useState } from "react";
import { Button } from "../components/ui/button";
import { Combobox } from "../components/ui/combobox";
import { EmptyState } from "../components/ui/empty-state";
import { Field } from "../components/ui/field";
import { Input } from "../components/ui/input";
import { PanelHeading } from "../components/ui/panel-heading";
import { showToast } from "../components/ui/toast";
import { invalidateKeys, workspaceInvalidation } from "../lib/queryClient";
import { addSharedTaskDependency, createSharedCollaborationTask, listSharedTaskPage, removeSharedTaskDependency, updateSharedCollaborationTask, type TaskDependencies } from "../lib/sharedApi";
import { useServerState } from "../lib/useServerState";
import type { CollaborationTask } from "../types";
import { apiMessage } from "./format";
import { navigate, taskPath } from "./router";

function TaskLink({ workspaceId, taskKey, title }: { workspaceId: string; taskKey: string; title: string }) {
  const path = taskPath(workspaceId, taskKey);
  return <a href={path} onClick={(event) => { if (event.button === 0 && !event.metaKey && !event.ctrlKey && !event.shiftKey) { event.preventDefault(); navigate(path); } }}>{taskKey} {title}</a>;
}

/** The words that say how far a task's sub-tasks have come, for the line under the heading. */
export function childSummary(children: Array<{ status: string }>): string {
  if (!children.length) return "No sub-tasks.";
  const open = children.filter((child) => child.status !== "done").length;
  return open === 0 ? `All ${children.length} sub-tasks are done.` : `${open} of ${children.length} sub-tasks ${open === 1 ? "is" : "are"} still open.`;
}

/**
 * Sub-tasks and dependencies on the task page (V0.11.12). A sub-task has its own owner, status and page; finishing the parent does not
 * finish it. A task says in words what blocks it, and a loop or a nesting that is too deep is refused with the reason the server gives.
 */
export function TaskRelations({ accessToken, canWrite, children, dependencies, parentKey, task, workspaceId }: {
  accessToken: string;
  canWrite: boolean;
  children: CollaborationTask[];
  dependencies: TaskDependencies;
  parentKey: string | null;
  task: CollaborationTask;
  workspaceId: string;
}) {
  const [title, setTitle] = useState("");
  const [search, setSearch] = useState("");
  const [other, setOther] = useState("");
  const [busy, setBusy] = useState(false);
  const [found] = useServerState<CollaborationTask[]>({
    key: ["workspace", workspaceId, "tasks", "pick", search],
    fetch: async () => (await listSharedTaskPage(accessToken, workspaceId, { q: search, sort: "updated" }, { limit: 20, offset: 0 })).tasks,
    initial: [],
    enabled: canWrite,
    keepPrevious: true,
  });
  const options = found.filter((entry) => entry.id !== task.id).map((entry) => ({ label: `${entry.key} ${entry.title}`, value: entry.id }));
  const refresh = () => invalidateKeys([...workspaceInvalidation.tasks(workspaceId)]);

  async function attempt(work: () => Promise<void>, failure: string) {
    setBusy(true);
    try { await work(); await refresh(); } catch (error) { showToast("error", apiMessage(error, failure)); } finally { setBusy(false); }
  }

  const addChild = (event: FormEvent<HTMLFormElement>) => {
    event.preventDefault();
    if (!title.trim()) return Promise.resolve();
    return attempt(async () => {
      await createSharedCollaborationTask(accessToken, workspaceId, { title: title.trim(), description: "", status: "open", priority: task.priority, parentTaskId: task.id });
      setTitle("");
      showToast("success", "Sub-task added.");
    }, "The sub-task could not be added.");
  };
  const detach = () => attempt(async () => {
    await updateSharedCollaborationTask(accessToken, task.id, { title: task.title, description: task.description, status: task.status, priority: task.priority, assigneeUserId: task.assignee?.id, artifactId: task.artifact_id ?? undefined, dueAt: task.due_at ?? undefined, parentTaskId: "", expectedVersion: task.version });
    showToast("success", "The task is no longer a sub-task.");
  }, "The task could not be moved.");
  const moveUnder = () => attempt(async () => {
    if (!other) return;
    await updateSharedCollaborationTask(accessToken, task.id, { title: task.title, description: task.description, status: task.status, priority: task.priority, assigneeUserId: task.assignee?.id, artifactId: task.artifact_id ?? undefined, dueAt: task.due_at ?? undefined, parentTaskId: other, expectedVersion: task.version });
    setOther("");
    showToast("success", "The task is now a sub-task.");
  }, "The task could not be moved.");
  const addBlock = (side: "blocker" | "blocked") => attempt(async () => {
    if (!other) return;
    await addSharedTaskDependency(accessToken, task.id, side === "blocker" ? { blockerId: other } : { blockedId: other });
    setOther("");
    showToast("success", side === "blocker" ? "Added as something that blocks this task." : "This task now blocks it.");
  }, "That could not be added.");
  const removeBlock = (id: string) => attempt(async () => {
    await removeSharedTaskDependency(accessToken, id);
    showToast("success", "Removed.");
  }, "That could not be removed.");

  return (
    <section className="shared-record-panel">
      <PanelHeading icon={TreeStructure} title="Sub-tasks and blockers" />
      {dependencies.explanation ? <p className="shared-task-blocked" role="status">{dependencies.explanation}</p> : null}
      <h3>Sub-tasks</h3>
      {parentKey ? <p className="shared-muted-copy">This is a sub-task of <TaskLink taskKey={parentKey} title="" workspaceId={workspaceId} />. {canWrite ? <Button disabled={busy} onClick={() => void detach()} type="button" variant="secondary">Make it a task of its own</Button> : null}</p> : null}
      <p className="shared-muted-copy">{childSummary(children)}</p>
      {children.length ? <ul>{children.map((child) => <li key={child.id}><TaskLink taskKey={child.key} title={child.title} workspaceId={workspaceId} /> <span className="shared-muted-copy">{child.state_name}{child.assignee ? `, ${child.assignee.display_name}` : ""}</span></li>)}</ul> : <EmptyState description="Break the work into tasks with their own owner and status." title="No sub-tasks" />}
      {canWrite ? <form className="shared-task-reference-add" onSubmit={(event) => void addChild(event)}>
        <Field label="New sub-task"><Input onChange={(event) => setTitle(event.target.value)} placeholder="What needs to happen?" value={title} /></Field>
        <Button busy={busy} disabled={!title.trim()} type="submit" variant="secondary">Add sub-task</Button>
      </form> : null}
      <h3>Blockers</h3>
      <p className="shared-muted-copy">A blocker informs; finishing it never completes this task.</p>
      {dependencies.blocked_by.length ? <ul>{dependencies.blocked_by.map((item) => <li key={item.id}>Blocked by <TaskLink taskKey={item.blocker.key} title={item.blocker.title} workspaceId={workspaceId} /> <span className="shared-muted-copy">{item.blocker.status === "done" ? "done" : "open"}</span>{canWrite ? <Button disabled={busy} onClick={() => void removeBlock(item.id)} type="button" variant="secondary">Remove</Button> : null}</li>)}</ul> : null}
      {dependencies.blocks.length ? <ul>{dependencies.blocks.map((item) => <li key={item.id}>Blocks <TaskLink taskKey={item.blocked.key} title={item.blocked.title} workspaceId={workspaceId} />{canWrite ? <Button disabled={busy} onClick={() => void removeBlock(item.id)} type="button" variant="secondary">Remove</Button> : null}</li>)}</ul> : null}
      {!dependencies.blocked_by.length && !dependencies.blocks.length ? <p className="shared-muted-copy">Nothing blocks this task and it blocks nothing.</p> : null}
      {canWrite ? <div className="shared-task-reference-add">
        <Field label="Another task">{(control) => <Combobox aria-label="Another task" id={control.id} noneLabel="Choose a task" onSearch={setSearch} onValueChange={setOther} options={options} value={other} />}</Field>
        <Button busy={busy} disabled={!other} onClick={() => void addBlock("blocker")} type="button" variant="secondary">It blocks this task</Button>
        <Button busy={busy} disabled={!other} onClick={() => void addBlock("blocked")} type="button" variant="secondary">This task blocks it</Button>
        <Button busy={busy} disabled={!other} onClick={() => void moveUnder()} type="button" variant="secondary">Make this a sub-task of it</Button>
      </div> : null}
    </section>
  );
}
