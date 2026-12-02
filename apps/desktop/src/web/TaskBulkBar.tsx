import { useState } from "react";
import { Button } from "../components/ui/button";
import { Dropdown } from "../components/ui/dropdown";
import { showToast } from "../components/ui/toast";
import { invalidateKeys, workspaceInvalidation } from "../lib/queryClient";
import { bulkSharedTasks, type BulkResultView, type BulkTaskChanges } from "../lib/sharedApi";
import type { CollaborationTask } from "../types";
import { apiMessage } from "./format";
import { useTaskLabels } from "./TaskLabels";

const NO_CHANGE = "__none__";
const UNASSIGN = "__unassign__";

/** What the bar's menus say, as the changes the server takes: only what was chosen. */
export function buildBulkChanges(form: { assignee: string; addLabel: string; removeLabel: string; clearMilestone: boolean }): BulkTaskChanges {
  const changes: BulkTaskChanges = {};
  if (form.assignee === UNASSIGN) changes.assignee_user_id = "";
  else if (form.assignee !== NO_CHANGE) changes.assignee_user_id = form.assignee;
  if (form.addLabel !== NO_CHANGE) changes.add_label_ids = [form.addLabel];
  if (form.removeLabel !== NO_CHANGE) changes.remove_label_ids = [form.removeLabel];
  if (form.clearMilestone) changes.milestone_id = "";
  return changes;
}

/** After a change, the tasks that stay selected: the ones that were refused, so the person can see and retry them. */
export function remainingSelection(result: BulkResultView): string[] {
  return result.items.filter((item) => item.outcome === "refused").map((item) => item.task_id);
}

/** The counts of a result in a sentence, for a preview or an applied change. */
export function resultSummary(result: BulkResultView): string {
  const parts = [`${result.succeeded} ${result.dry_run ? "would change" : "changed"}`, `${result.unchanged} already so`, `${result.refused} refused`];
  return parts.join(", ");
}

/**
 * Change several tasks at once (V0.11.16): choose tasks in the list, set an assignee, add or remove a label or clear the milestone,
 * *Preview* says for each task what would happen, and *Apply* does it. Each task is checked on its own; the ones that fail stay selected.
 */
export function TaskBulkBar({ accessToken, members, onSelection, selected, tasks, workspaceId }: {
  accessToken: string;
  members: Array<{ user: { id: string; display_name: string } }>;
  onSelection: (ids: string[]) => void;
  selected: string[];
  tasks: CollaborationTask[];
  workspaceId: string;
}) {
  const [labels] = useTaskLabels(accessToken, workspaceId);
  const [assignee, setAssignee] = useState(NO_CHANGE);
  const [addLabel, setAddLabel] = useState(NO_CHANGE);
  const [removeLabel, setRemoveLabel] = useState(NO_CHANGE);
  const [clearMilestone, setClearMilestone] = useState(false);
  const [result, setResult] = useState<BulkResultView | null>(null);
  const [busy, setBusy] = useState(false);
  const changes = buildBulkChanges({ assignee, addLabel, removeLabel, clearMilestone });
  const chosen = tasks.filter((task) => selected.includes(task.id));
  const hasChange = Object.keys(changes).length > 0;

  async function run(dryRun: boolean) {
    setBusy(true);
    try {
      const answer = await bulkSharedTasks(accessToken, workspaceId, { tasks: chosen.map((task) => ({ id: task.id, version: task.version })), changes, dryRun });
      setResult(answer);
      if (!dryRun) {
        onSelection(remainingSelection(answer));
        await invalidateKeys([...workspaceInvalidation.tasks(workspaceId), ...workspaceInvalidation.metrics(workspaceId)]);
        showToast(answer.refused ? "warning" : "success", `${resultSummary(answer)}.${answer.refused ? " The refused ones stay selected." : ""}`);
      }
    } catch (error) {
      showToast("error", apiMessage(error, "The change could not be made."));
    } finally { setBusy(false); }
  }

  if (!selected.length) return null;
  return (
    <section aria-label="Change the selected tasks" className="shared-task-bulk">
      <strong>{selected.length} selected</strong>
      <Dropdown aria-label="Assign the selected tasks" onValueChange={(value) => { setAssignee(value); setResult(null); }} options={[{ label: "Assignee: no change", value: NO_CHANGE }, { label: "Unassign", value: UNASSIGN }, ...members.map((member) => ({ label: `Assign to ${member.user.display_name}`, value: member.user.id }))]} value={assignee} />
      <Dropdown aria-label="Add a label to the selected tasks" onValueChange={(value) => { setAddLabel(value); setResult(null); }} options={[{ label: "Add label: none", value: NO_CHANGE }, ...labels.map((label) => ({ label: `Add ${label.name}`, value: label.id }))]} value={addLabel} />
      <Dropdown aria-label="Remove a label from the selected tasks" onValueChange={(value) => { setRemoveLabel(value); setResult(null); }} options={[{ label: "Remove label: none", value: NO_CHANGE }, ...labels.map((label) => ({ label: `Remove ${label.name}`, value: label.id }))]} value={removeLabel} />
      <label><input checked={clearMilestone} onChange={(event) => { setClearMilestone(event.target.checked); setResult(null); }} type="checkbox" /> Take out of their milestone</label>
      <Button busy={busy} disabled={!hasChange} onClick={() => void run(true)} type="button" variant="secondary">Preview</Button>
      <Button busy={busy} disabled={!hasChange || !result || !result.dry_run} onClick={() => void run(false)} type="button" variant="main">Apply</Button>
      <Button onClick={() => { onSelection([]); setResult(null); }} type="button" variant="secondary">Clear selection</Button>
      {result ? (
        <div aria-live="polite" role="status">
          <p>{result.dry_run ? "Preview: " : "Done: "}{resultSummary(result)}.</p>
          <ul>{result.items.map((item) => <li key={item.task_id}>{item.key} {item.title}: {item.outcome === "ok" ? (result.dry_run ? "would change" : "changed") : item.outcome === "unchanged" ? "already so" : `refused${item.reason ? `, ${item.reason}` : ""}`}</li>)}</ul>
        </div>
      ) : null}
    </section>
  );
}
