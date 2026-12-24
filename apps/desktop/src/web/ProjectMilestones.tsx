import { useState } from "react";
import { Button } from "../components/ui/button";
import { useConfirm } from "../components/ui/confirm-dialog";
import { Dialog, DialogCancel } from "../components/ui/dialog";
import { Dropdown } from "../components/ui/dropdown";
import { EmptyState } from "../components/ui/empty-state";
import { Field } from "../components/ui/field";
import { Input } from "../components/ui/input";
import { PanelHeading } from "../components/ui/panel-heading";
import { Textarea } from "../components/ui/textarea";
import { showToast } from "../components/ui/toast";
import { invalidateKeys, workspaceInvalidation, workspaceKeys } from "../lib/queryClient";
import { completeSharedMilestone, createSharedMilestone, deleteSharedMilestone, listSharedMilestones, reopenSharedMilestone, updateSharedMilestone, type Milestone, type MilestoneInput } from "../lib/sharedApi";
import { useServerState } from "../lib/useServerState";
import { apiMessage } from "./format";
import { NAME_CHARS } from "../lib/limits";

const EMPTY: MilestoneInput = { name: "", description: "", dueDate: "", completionRule: "all_tasks" };

/** A milestone's counts in words: what is done, what remains and what is overdue, so a lead sees what is counted. */
export function milestoneCounts(milestone: Pick<Milestone, "task_count" | "done_count" | "remaining_count" | "overdue_task_count">): string {
  if (milestone.task_count === 0) return "No tasks counted yet";
  const parts = [`${milestone.done_count} done`, `${milestone.remaining_count} remaining`];
  if (milestone.overdue_task_count > 0) parts.push(`${milestone.overdue_task_count} overdue`);
  return `${parts.join(", ")} of ${milestone.task_count}`;
}

/** Whether a milestone is complete, open or overdue, as one word. */
export function milestoneState(milestone: Pick<Milestone, "completed" | "overdue">): string {
  return milestone.completed ? "Complete" : milestone.overdue ? "Overdue" : "Open";
}

/**
 * A project's milestones (V0.11.19): named, dated groups of its tasks. Each says in words what it counts. Changing a date moves no
 * task. A milestone completes by itself when all its tasks are done, or when a person marks it complete.
 */
export function ProjectMilestones({ accessToken, canWrite, projectId, workspaceId }: { accessToken: string; canWrite: boolean; projectId: string; workspaceId: string }) {
  const confirm = useConfirm();
  const key = workspaceKeys.milestones(workspaceId, projectId);
  const [milestones, , query] = useServerState<Milestone[]>({ key, fetch: () => listSharedMilestones(accessToken, projectId), initial: [] });
  const [editing, setEditing] = useState<{ id: string | null; input: MilestoneInput } | null>(null);
  const [busy, setBusy] = useState(false);
  const refresh = () => invalidateKeys([key, ...workspaceInvalidation.tasks(workspaceId)]);

  async function attempt(work: () => Promise<void>, failure: string) {
    setBusy(true);
    try { await work(); await refresh(); } catch (error) { showToast("error", apiMessage(error, failure)); } finally { setBusy(false); }
  }
  const save = () => attempt(async () => {
    if (!editing) return;
    const input = { ...editing.input, name: editing.input.name.trim() };
    if (editing.id) await updateSharedMilestone(accessToken, editing.id, input);
    else await createSharedMilestone(accessToken, projectId, input);
    setEditing(null);
    showToast("success", editing.id ? "Milestone saved. No task was moved." : "Milestone created.");
  }, "The milestone could not be saved.");
  const toggle = (milestone: Milestone) => attempt(async () => {
    if (milestone.completed) await reopenSharedMilestone(accessToken, milestone.id);
    else await completeSharedMilestone(accessToken, milestone.id);
  }, "The milestone could not be changed.");
  const remove = async (milestone: Milestone) => {
    if (!(await confirm({ action: "Delete", danger: true, description: "Its tasks stay in the project; they only stop counting toward it.", title: `Delete the milestone “${milestone.name}”?` }))) return;
    await attempt(async () => { await deleteSharedMilestone(accessToken, milestone.id); showToast("success", "Milestone deleted."); }, "The milestone could not be deleted.");
  };

  return (
    <section className="shared-record-panel">
      <PanelHeading actions={canWrite ? <Button onClick={() => setEditing({ id: null, input: EMPTY })} type="button" variant="secondary">New milestone</Button> : null} description={<>{milestones.length} {milestones.length === 1 ? "milestone" : "milestones"}</>} title="Milestones" />
      {milestones.length ? (
        <ul className="shared-task-references">{milestones.map((milestone) => (
          <li key={milestone.id}>
            <strong>{milestone.name}</strong> <span className="shared-muted-copy">{milestoneState(milestone)}{milestone.due_date ? `, due ${milestone.due_date}` : ""}. {milestoneCounts(milestone)}.</span>
            <p className="shared-muted-copy">{milestone.explanation}</p>
            {canWrite ? <>
              <Button disabled={busy} onClick={() => setEditing({ id: milestone.id, input: { name: milestone.name, description: milestone.description, dueDate: milestone.due_date ?? "", completionRule: milestone.completion_rule } })} type="button" variant="secondary">Edit</Button>
              {milestone.completion_rule === "manual" || milestone.completed ? <Button disabled={busy} onClick={() => void toggle(milestone)} type="button" variant="secondary">{milestone.completed ? "Reopen" : "Mark complete"}</Button> : null}
              <Button disabled={busy} onClick={() => void remove(milestone)} type="button" variant="secondary">Delete</Button>
            </> : null}
          </li>
        ))}</ul>
      ) : query.isLoading ? null : <EmptyState description="A milestone groups some of the project's tasks under a name and a date." title="No milestones yet" />}
      <Dialog footer={<><DialogCancel onClick={() => setEditing(null)} /><Button busy={busy} disabled={!editing?.input.name.trim()} type="submit" variant="main">Save milestone</Button></>} onClose={() => setEditing(null)} onSubmit={() => void save()} open={editing !== null} title={editing?.id ? "Edit the milestone" : "New milestone"}>
        {editing ? <>
          <Field label="Name" required><Input maxLength={NAME_CHARS} onChange={(event) => setEditing({ ...editing, input: { ...editing.input, name: event.target.value } })} value={editing.input.name} /></Field>
          <Field label="Description"><Textarea onChange={(event) => setEditing({ ...editing, input: { ...editing.input, description: event.target.value } })} value={editing.input.description} /></Field>
          <Field label="Date"><Input onChange={(event) => setEditing({ ...editing, input: { ...editing.input, dueDate: event.target.value } })} type="date" value={editing.input.dueDate} /></Field>
          <Field label="Completes">{(control) => <Dropdown id={control.id} onValueChange={(value) => setEditing({ ...editing, input: { ...editing.input, completionRule: value as MilestoneInput["completionRule"] } })} options={[{ label: "When all its tasks are done", value: "all_tasks" }, { label: "When a person marks it complete", value: "manual" }]} value={editing.input.completionRule} />}</Field>
          <p className="shared-muted-copy">The date states an intent: changing it moves no task.</p>
        </> : null}
      </Dialog>
    </section>
  );
}
