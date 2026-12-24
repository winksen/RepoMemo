import { useState } from "react";
import { Button } from "../components/ui/button";
import { Dialog, DialogCancel } from "../components/ui/dialog";
import { Dropdown } from "../components/ui/dropdown";
import { Field } from "../components/ui/field";
import { Input } from "../components/ui/input";
import { showToast } from "../components/ui/toast";
import { invalidateKeys, workspaceInvalidation, workspaceKeys } from "../lib/queryClient";
import { createSharedWorkflowState, deleteSharedWorkflowState, listSharedWorkflow, updateSharedWorkflowState, type WorkflowStateView } from "../lib/sharedApi";
import { useServerState } from "../lib/useServerState";
import { TASK_COLUMNS } from "./constants";
import { apiMessage } from "./format";
import { LearnMore } from "../components/ui/learn-more";
import { LABEL_CHARS } from "../lib/limits";

export function useWorkflow(accessToken: string, workspaceId: string) {
  return useServerState<WorkflowStateView[]>({ key: workspaceKeys.workflow(workspaceId), fetch: () => listSharedWorkflow(accessToken, workspaceId), initial: [] });
}

/** The places a removed state's tasks can go: the four built-in states and every other named one. */
export function moveTargets(states: WorkflowStateView[], removing: string): Array<{ label: string; value: string }> {
  return states.filter((state) => state.id !== removing).map((state) => ({ label: state.builtin ? state.name : `${state.name} (${state.category.replace("_", " ")})`, value: state.id }));
}

const CATEGORY_OPTIONS = TASK_COLUMNS.map((column) => ({ label: column.label, value: column.status }));

/**
 * The workspace's named task states (V0.11.13+: V0.11.14), for administrators: each is mapped to one of the four categories that
 * reports and integrations read. Removing a state that holds tasks asks where they go, and nothing is lost.
 */
export function WorkflowStates({ accessToken, workspaceId }: { accessToken: string; workspaceId: string }) {
  const [states] = useWorkflow(accessToken, workspaceId);
  const [name, setName] = useState("");
  const [category, setCategory] = useState("in_progress");
  const [editing, setEditing] = useState<WorkflowStateView | null>(null);
  const [editName, setEditName] = useState("");
  const [editCategory, setEditCategory] = useState("open");
  const [removing, setRemoving] = useState<WorkflowStateView | null>(null);
  const [moveTo, setMoveTo] = useState("");
  const [busy, setBusy] = useState(false);
  const refresh = () => invalidateKeys([workspaceKeys.workflow(workspaceId), ...workspaceInvalidation.tasks(workspaceId), ...workspaceInvalidation.metrics(workspaceId)]);

  async function attempt(work: () => Promise<void>, failure: string) {
    setBusy(true);
    try { await work(); await refresh(); } catch (error) { showToast("error", apiMessage(error, failure)); } finally { setBusy(false); }
  }
  const named = states.filter((state) => !state.builtin);
  const add = () => attempt(async () => {
    await createSharedWorkflowState(accessToken, workspaceId, name.trim(), category);
    setName("");
    showToast("success", "State added.");
  }, "The state could not be added.");
  const save = () => attempt(async () => {
    if (!editing) return;
    await updateSharedWorkflowState(accessToken, editing.id, editName.trim(), editCategory);
    setEditing(null);
    showToast("success", "State saved. Its tasks follow its category.");
  }, "The state could not be saved.");
  const remove = () => attempt(async () => {
    if (!removing) return;
    await deleteSharedWorkflowState(accessToken, removing.id, removing.task_count > 0 ? moveTo : undefined);
    setRemoving(null);
    showToast("success", removing.task_count > 0 ? "State removed and its tasks moved." : "State removed.");
  }, "The state could not be removed.");

  return (
    <details className="shared-task-labels">
      <summary>Workflow states ({states.length})</summary>
      <p className="shared-muted-copy">Open, In progress, Blocked and Done always exist; a named state belongs to one and reports count by it. <LearnMore topic="workflow-states-detail" /></p>
      <ul>{states.map((state) => (
        <li key={state.id}>
          {state.name} <span className="shared-muted-copy">{state.builtin ? "built in" : `counts as ${state.category.replace("_", " ")}`}, {state.task_count} {state.task_count === 1 ? "task" : "tasks"}</span>
          {!state.builtin ? <>
            <Button onClick={() => { setEditing(state); setEditName(state.name); setEditCategory(state.category); }} type="button" variant="secondary">Edit</Button>
            <Button onClick={() => { setRemoving(state); setMoveTo(""); }} type="button" variant="secondary">Remove</Button>
          </> : null}
        </li>
      ))}</ul>
      <div className="shared-task-label-edit">
        <Field label="New state"><Input maxLength={LABEL_CHARS} onChange={(event) => setName(event.target.value)} placeholder="For example, Review" value={name} /></Field>
        <Field label="Counts as">{(control) => <Dropdown id={control.id} onValueChange={setCategory} options={CATEGORY_OPTIONS} value={category} />}</Field>
        <Button busy={busy} disabled={!name.trim() || named.length >= 20} onClick={() => void add()} type="button" variant="secondary">Add state</Button>
      </div>
      <Dialog footer={<><DialogCancel onClick={() => setEditing(null)} /><Button busy={busy} disabled={!editName.trim()} type="submit" variant="main">Save state</Button></>} onClose={() => setEditing(null)} onSubmit={() => void save()} open={editing !== null} title="Edit the state">
        <Field label="Name" required><Input maxLength={LABEL_CHARS} onChange={(event) => setEditName(event.target.value)} value={editName} /></Field>
        <Field label="Counts as">{(control) => <Dropdown id={control.id} onValueChange={setEditCategory} options={CATEGORY_OPTIONS} value={editCategory} />}</Field>
      </Dialog>
      <Dialog
        description={removing && removing.task_count > 0 ? `${removing.task_count} ${removing.task_count === 1 ? "task is" : "tasks are"} in this state. Choose where they go; nothing is deleted.` : "No task is in this state."}
        footer={<><DialogCancel onClick={() => setRemoving(null)} /><Button busy={busy} disabled={Boolean(removing && removing.task_count > 0 && !moveTo)} type="submit" variant="danger">Remove</Button></>}
        onClose={() => setRemoving(null)}
        onSubmit={() => void remove()}
        open={removing !== null}
        title={removing ? `Remove “${removing.name}”?` : "Remove the state"}
      >
        {removing && removing.task_count > 0 ? <Field label="Move its tasks to">{(control) => <Dropdown id={control.id} onValueChange={setMoveTo} options={[{ label: "Choose a state", value: "" }, ...moveTargets(states, removing.id)]} value={moveTo} />}</Field> : null}
      </Dialog>
    </details>
  );
}
