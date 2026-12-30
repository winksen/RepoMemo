import { LinkIcon, TrashIcon as Trash } from "@phosphor-icons/react";
import { useState } from "react";
import { Button } from "../components/ui/button";
import { Combobox } from "../components/ui/combobox";
import { EmptyState } from "../components/ui/empty-state";
import { Field } from "../components/ui/field";
import { ICON_SIZE } from "../components/ui/icon";
import { IconButton } from "../components/ui/icon-button";
import { PanelHeading } from "../components/ui/panel-heading";
import { showToast } from "../components/ui/toast";
import { invalidateKeys, workspaceKeys } from "../lib/queryClient";
import { addSharedTaskReference, listSharedTaskReferences, listSharedTasksCiting, removeSharedTaskReference, type CitingTask, type TaskReference } from "../lib/sharedApi";
import { useServerState } from "../lib/useServerState";
import { apiMessage } from "./format";
import { navigate, taskPath } from "./router";
import { useArtifactPicker, useMemoryCards } from "./workspace/data";

/** The value of a picker option: the kind and the id, so a file and a card with the same id cannot be mixed up. */
export function referenceValue(kind: "evidence" | "memory_card", targetId: string): string {
  return `${kind}:${targetId}`;
}

export function parseReferenceValue(value: string): { kind: "evidence" | "memory_card"; targetId: string } | null {
  const [kind, ...rest] = value.split(":");
  const targetId = rest.join(":");
  return (kind === "evidence" || kind === "memory_card") && targetId ? { kind, targetId } : null;
}

/**
 * What a task cites (V0.11.11): any number of files and memory cards (up to 50), such as the decision that created it. A target that
 * was deleted shows as unavailable instead of as stale text.
 */
export function TaskReferences({ accessToken, canWrite, onOpenArtifact, onOpenMemoryCard, taskId, workspaceId }: {
  accessToken: string;
  canWrite: boolean;
  onOpenArtifact: (artifactId: string) => void;
  onOpenMemoryCard: (cardId: string) => void;
  taskId: string;
  workspaceId: string;
}) {
  const key = workspaceKeys.taskReferences(workspaceId, taskId);
  const [references] = useServerState<TaskReference[]>({ key, fetch: () => listSharedTaskReferences(accessToken, taskId), initial: [] });
  const picker = useArtifactPicker(accessToken, workspaceId, canWrite);
  const [cards] = useMemoryCards(accessToken, workspaceId);
  const [chosen, setChosen] = useState("");
  const [busy, setBusy] = useState(false);
  const cited = new Set(references.map((reference) => referenceValue(reference.kind, reference.target_id)));
  const options = [
    ...picker.files.map((file) => ({ label: `File: ${file.title}`, value: referenceValue("evidence", file.id) })),
    ...cards.map((card) => ({ label: `Memory card: ${card.title}`, value: referenceValue("memory_card", card.id) })),
  ].filter((option) => !cited.has(option.value));

  async function attempt(work: () => Promise<void>, failure: string) {
    setBusy(true);
    try { await work(); } catch (error) { showToast("error", apiMessage(error, failure)); } finally { setBusy(false); }
  }

  const add = () => attempt(async () => {
    const target = parseReferenceValue(chosen);
    if (!target) return;
    await addSharedTaskReference(accessToken, taskId, target);
    setChosen("");
    await invalidateKeys([key]);
    showToast("success", "Added to what the task cites.");
  }, "That could not be added.");

  const remove = (reference: TaskReference) => attempt(async () => {
    await removeSharedTaskReference(accessToken, taskId, reference.id);
    await invalidateKeys([key]);
    showToast("success", "Removed from what the task cites.");
  }, "That could not be removed.");

  return (
    <section className="shared-record-panel">
      <PanelHeading description={<>{references.length} cited</>} icon={LinkIcon} title="Evidence and decisions" />
      {references.length ? (
        <ul className="shared-task-references">{references.map((reference) => (
          <li key={reference.id}>
            {reference.available
              ? <Button onClick={() => (reference.kind === "memory_card" ? onOpenMemoryCard(reference.target_id) : onOpenArtifact(reference.target_id))} type="button" variant="secondary">{reference.kind === "memory_card" ? "Memory card" : "File"}: {reference.title}</Button>
              : <span>{reference.kind === "memory_card" ? "Memory card" : "File"}: unavailable (it was deleted)</span>}
            {reference.note ? <span className="shared-muted-copy"> {reference.note}</span> : null}
            {canWrite ? <IconButton disabled={busy} label={`Stop citing ${reference.title ?? "this item"}`} onClick={() => void remove(reference)}><Trash size={ICON_SIZE.sm} /></IconButton> : null}
          </li>
        ))}</ul>
      ) : <EmptyState description="Cite the decision or the evidence that led to this task." title="Nothing cited yet" />}
      {canWrite ? (
        <div className="shared-task-reference-add">
          <Field label="Cite a file or a memory card">{(control) => <Combobox aria-label="Cite a file or a memory card" emptyLabel="Nothing matches" id={control.id} noneLabel="Choose what to cite" onSearch={picker.search} onValueChange={setChosen} options={options} value={chosen} />}</Field>
          <Button busy={busy} disabled={!chosen} onClick={() => void add()} type="button" variant="main">Cite</Button>
        </div>
      ) : null}
    </section>
  );
}

/** The other direction (V0.11.11): the tasks that cite this file or card, each a link to its page. */
export function CitingTasks({ accessToken, kind, targetId, workspaceId }: { accessToken: string; kind: "evidence" | "memory_card"; targetId: string; workspaceId: string }) {
  const [tasks] = useServerState<CitingTask[]>({ key: workspaceKeys.tasksCiting(workspaceId, kind, targetId), fetch: () => listSharedTasksCiting(accessToken, workspaceId, kind, targetId), initial: [] });
  if (!tasks.length) return null;
  return (
    <section className="shared-record-panel">
      <h2>Tasks that cite this {kind === "memory_card" ? "card" : "file"}</h2>
      <ul className="shared-task-references">{tasks.map((task) => (
        <li key={task.task_id}>
          <a href={taskPath(workspaceId, task.key)} onClick={(event) => { if (event.button === 0 && !event.metaKey && !event.ctrlKey && !event.shiftKey) { event.preventDefault(); navigate(taskPath(workspaceId, task.key)); } }}>{task.key} {task.title}</a>
          <span className="shared-muted-copy"> {task.status.replace("_", " ")}{task.assignee_name ? `, ${task.assignee_name}` : ""}{task.project_name ? `, ${task.project_name}` : ""}</span>
        </li>
      ))}</ul>
    </section>
  );
}
