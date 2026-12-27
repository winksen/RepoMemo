import { useState } from "react";
import { Button } from "../../components/ui/button";
import { Dropdown } from "../../components/ui/dropdown";
import { Field } from "../../components/ui/field";
import { showToast } from "../../components/ui/toast";
import { addSharedTaskReference, bulkSharedArtifacts, getSharedArtifact, getSharedArtifactLabels, getSharedArtifactLifecycle, removeSharedTaskReference, setSharedArtifactLabels, updateSharedArtifactLifecycle, type TaskLabel } from "../../lib/sharedApi";
import { workspaceInvalidation, invalidateKeys } from "../../lib/queryClient";
import { undoFailure } from "../../lib/undo";
import type { ArtifactLifecycleStatus, CollaborationTask, Folder, SearchResult } from "../../types";
import { apiMessage } from "../format";

type Action = "label" | "move" | "verify" | "task";
/** What undoes one file's change. */
type Undo = () => Promise<unknown>;

/** One change for several chosen results (V0.14.127): previewed, then applied file by file, and undone from the message. */
export function ResultActions({ accessToken, chosen, folders, labels, onDone, tasks, workspaceId }: { accessToken: string; chosen: SearchResult[]; folders: Folder[]; labels: TaskLabel[]; onDone: () => void; tasks: CollaborationTask[]; workspaceId: string }) {
  const [action, setAction] = useState<Action>("verify");
  const [target, setTarget] = useState("");
  const [previewing, setPreviewing] = useState(false);
  const [busy, setBusy] = useState(false);
  const files = [...new Map(chosen.map((result) => [result.artifact_id, result])).values()];
  const targets = action === "label" ? labels.map((label) => ({ label: label.name, value: label.id }))
    : action === "move" ? [{ label: "Top level", value: "top" }, ...folders.map((folder) => ({ label: folder.name, value: folder.id }))]
    : action === "task" ? tasks.filter((task) => task.status !== "done").map((task) => ({ label: `${task.key} ${task.title}`, value: task.id }))
    : [];
  const ready = action === "verify" || targets.some((one) => one.value === target);
  const targetName = targets.find((one) => one.value === target)?.label;
  const summary = action === "verify" ? "marked verified" : action === "move" ? `moved to ${targetName}` : action === "label" ? `labelled ${targetName}` : `added to ${targetName}`;

  async function change(id: string): Promise<Undo | null> {
    if (action === "label") {
      const before = (await getSharedArtifactLabels(accessToken, id)).map((label) => label.id);
      if (before.includes(target)) return null;
      await setSharedArtifactLabels(accessToken, id, [...before, target]);
      return () => setSharedArtifactLabels(accessToken, id, before);
    }
    if (action === "task") {
      const added = await addSharedTaskReference(accessToken, target, { kind: "evidence", targetId: id });
      return () => removeSharedTaskReference(accessToken, target, added.id);
    }
    if (action === "verify") {
      const before = await getSharedArtifactLifecycle(accessToken, id);
      if (before.status === "verified") return null;
      const save = (status: ArtifactLifecycleStatus) => updateSharedArtifactLifecycle(accessToken, id, { status, ownerUserId: before.owner?.id ?? null, reviewNote: before.review_note ?? "", supersededByArtifactId: before.superseded_by_artifact_id ?? null });
      await save("verified");
      return () => save(before.status);
    }
    const before = (await getSharedArtifact(accessToken, id)).summary.folder_id ?? null;
    const move = async (folderId: string | null) => {
      const moved = await bulkSharedArtifacts(accessToken, workspaceId, { action: "move", artifactIds: [id], folderId });
      if (moved.failed.length) throw new Error(moved.failed[0].message);
    };
    const to = target === "top" ? null : target;
    if (before === to) return null;
    await move(to);
    return () => move(before);
  }

  async function refresh() {
    await invalidateKeys([...workspaceInvalidation.ledger(workspaceId), ...workspaceInvalidation.metrics(workspaceId), ...workspaceInvalidation.tasks(workspaceId)]);
  }

  async function apply() {
    setBusy(true);
    const undos: Undo[] = [];
    const failed: string[] = [];
    for (const file of files) {
      try {
        const undo = await change(file.artifact_id);
        if (undo) undos.push(undo);
      } catch (error) {
        failed.push(`${file.title}: ${apiMessage(error)}`);
      }
    }
    await refresh();
    setBusy(false);
    setPreviewing(false);
    if (failed.length) showToast("error", `${failed.length} could not be changed. ${failed[0]}`);
    if (undos.length) showToast("success", `${undos.length} ${undos.length === 1 ? "file" : "files"} ${summary}.`, { label: "Undo", run: async () => {
      try {
        for (const undo of undos) await undo();
        await refresh();
        showToast("success", "Undone.");
      } catch (error) {
        showToast("error", undoFailure(error));
      }
    } });
    else if (!failed.length) showToast("success", "Nothing needed changing.");
    onDone();
  }

  return <section aria-label="Chosen results" className="shared-result-actions">
    <strong>{files.length} {files.length === 1 ? "file" : "files"} chosen</strong>
    <Field label="Change">{(control) => <Dropdown id={control.id} onValueChange={(value) => { setAction(value as Action); setTarget(""); setPreviewing(false); }} options={[{ label: "Mark verified", value: "verify" }, { label: "Add a label", value: "label" }, { label: "Move to a folder", value: "move" }, { label: "Add to a task", value: "task" }]} value={action} />}</Field>
    {action === "verify" ? null : <Field label={action === "label" ? "Label" : action === "move" ? "Folder" : "Task"}>{(control) => <Dropdown id={control.id} onValueChange={(value) => { setTarget(value); setPreviewing(false); }} options={targets} placeholder="Choose" value={target} />}</Field>}
    {previewing ? <>
      <p className="shared-muted-copy" role="status">These will be {summary}:</p>
      <ul>{files.map((file) => <li key={file.artifact_id}>{file.title} <span className="shared-muted-copy">{file.path}</span></li>)}</ul>
      <Button busy={busy} onClick={() => void apply()} type="button" variant="main">Apply</Button>
    </> : <Button disabled={!ready} onClick={() => setPreviewing(true)} type="button" variant="secondary">Preview change</Button>}
  </section>;
}
