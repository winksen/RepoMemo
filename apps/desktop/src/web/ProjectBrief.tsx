import { TrashIcon as Trash } from "@phosphor-icons/react";
import { useState } from "react";
import { Button } from "../components/ui/button";
import { Combobox } from "../components/ui/combobox";
import { EmptyState } from "../components/ui/empty-state";
import { Field } from "../components/ui/field";
import { ICON_SIZE } from "../components/ui/icon";
import { IconButton } from "../components/ui/icon-button";
import { Input } from "../components/ui/input";
import { PanelHeading } from "../components/ui/panel-heading";
import { showToast } from "../components/ui/toast";
import { invalidateKeys, workspaceKeys } from "../lib/queryClient";
import { addSharedProjectReference, getSharedProjectBrief, listSharedProjectsCiting, removeSharedProjectReference, type Project, type ProjectBrief as Brief } from "../lib/sharedApi";
import { useServerState } from "../lib/useServerState";
import { apiMessage } from "./format";
import { parseReferenceValue, referenceValue } from "./TaskReferences";
import { ProjectLink } from "./workspace/ProjectsSection";
import { useArtifactPicker, useMemoryCards } from "./workspace/data";
import { NOTE_CHARS } from "../lib/limits";

/** The words under the brief's heading: what it is made of, so the goal can be explained from it. */
export function briefSummary(counts: { cards: number; files: number }): string {
  if (counts.cards + counts.files === 0) return "Nothing is cited yet.";
  const part = (n: number, one: string, many: string) => (n ? `${n} ${n === 1 ? one : many}` : "");
  return `Cites ${[part(counts.cards, "decision", "decisions"), part(counts.files, "file", "files")].filter(Boolean).join(" and ")}.`;
}

/**
 * A project's brief (V0.11.18): the decisions (memory cards) and the evidence behind its goal, cited by reference so that no text is
 * copied. A source that was deleted shows as unavailable, not as stale text.
 */
export function ProjectBrief({ accessToken, canWrite, onOpenArtifact, onOpenMemoryCard, projectId, workspaceId }: {
  accessToken: string;
  canWrite: boolean;
  onOpenArtifact: (artifactId: string) => void;
  onOpenMemoryCard: (cardId: string) => void;
  projectId: string;
  workspaceId: string;
}) {
  const key = workspaceKeys.projectBrief(workspaceId, projectId);
  const [brief] = useServerState<Brief | null>({ key, fetch: () => getSharedProjectBrief(accessToken, projectId), initial: null });
  const picker = useArtifactPicker(accessToken, workspaceId, canWrite);
  const [cards] = useMemoryCards(accessToken, workspaceId);
  const [chosen, setChosen] = useState("");
  const [note, setNote] = useState("");
  const [busy, setBusy] = useState(false);
  const references = brief?.references ?? [];
  const cited = new Set(references.map((reference) => referenceValue(reference.kind === "memory_card" ? "memory_card" : "evidence", reference.target_id)));
  const options = [
    ...cards.map((card) => ({ label: `Decision: ${card.title}`, value: referenceValue("memory_card", card.id) })),
    ...picker.files.map((file) => ({ label: `File: ${file.title}`, value: referenceValue("evidence", file.id) })),
  ].filter((option) => !cited.has(option.value));

  async function attempt(work: () => Promise<void>, failure: string) {
    setBusy(true);
    try { await work(); await invalidateKeys([key]); } catch (error) { showToast("error", apiMessage(error, failure)); } finally { setBusy(false); }
  }
  const add = () => attempt(async () => {
    const target = parseReferenceValue(chosen);
    if (!target) return;
    await addSharedProjectReference(accessToken, projectId, { ...target, note: note.trim() });
    setChosen(""); setNote("");
    showToast("success", "Added to the brief.");
  }, "That could not be added.");

  return (
    <section className="shared-record-panel">
      <PanelHeading description={briefSummary({ cards: references.filter((r) => r.kind === "memory_card").length, files: references.filter((r) => r.kind === "evidence").length })} title="Brief" />
      {references.length ? (
        <ul className="shared-task-references">{references.map((reference) => (
          <li key={reference.id}>
            {reference.available
              ? <Button onClick={() => (reference.kind === "memory_card" ? onOpenMemoryCard(reference.target_id) : onOpenArtifact(reference.target_id))} type="button" variant="secondary">{reference.kind === "memory_card" ? "Decision" : "File"}: {reference.title}</Button>
              : <span>{reference.kind === "memory_card" ? "Decision" : "File"}: unavailable (it was deleted)</span>}
            {reference.note ? <span className="shared-muted-copy"> {reference.note}</span> : null}
            {canWrite ? <IconButton disabled={busy} label={`Remove ${reference.title ?? "this source"} from the brief`} onClick={() => void attempt(async () => { await removeSharedProjectReference(accessToken, projectId, reference.id); showToast("success", "Removed from the brief."); }, "That could not be removed.")}><Trash size={ICON_SIZE.sm} /></IconButton> : null}
          </li>
        ))}</ul>
      ) : <EmptyState description="Cite the decisions and the evidence behind the goal, so a teammate can explain it without copying text." title="Nothing cited yet" />}
      {canWrite ? (
        <div className="shared-task-reference-add">
          <Field label="Cite a decision or a file">{(control) => <Combobox aria-label="Cite a decision or a file" emptyLabel="Nothing matches" id={control.id} noneLabel="Choose what to cite" onSearch={picker.search} onValueChange={setChosen} options={options} value={chosen} />}</Field>
          <Field label="Why" optional><Input maxLength={NOTE_CHARS} onChange={(event) => setNote(event.target.value)} value={note} /></Field>
          <Button busy={busy} disabled={!chosen} onClick={() => void add()} type="button" variant="main">Add to the brief</Button>
        </div>
      ) : null}
    </section>
  );
}

/** The backlinks (V0.11.18): the projects whose brief cites this card or file. */
export function CitingProjects({ accessToken, kind, targetId, workspaceId }: { accessToken: string; kind: "memory_card" | "evidence"; targetId: string; workspaceId: string }) {
  const [projects] = useServerState<Project[]>({ key: workspaceKeys.projectsCiting(workspaceId, kind, targetId), fetch: () => listSharedProjectsCiting(accessToken, workspaceId, kind, targetId), initial: [] });
  if (!projects.length) return null;
  return (
    <section className="shared-record-panel">
      <h2>Projects that cite this {kind === "memory_card" ? "decision" : "file"}</h2>
      <ul className="shared-task-references">{projects.map((project) => <li key={project.id}><ProjectLink project={project} workspaceId={workspaceId} /></li>)}</ul>
    </section>
  );
}
