import { useState } from "react";
import { addSharedTypedLink, getSharedConnections, removeSharedTypedLink, TYPED_RELATIONS } from "../lib/sharedApi";
import { workspaceKeys } from "../lib/queryClient";
import { useServerState } from "../lib/useServerState";
import type { Connection } from "../types";
import { Button } from "../components/ui/button";
import { Combobox } from "../components/ui/combobox";
import { Dialog } from "../components/ui/dialog";
import { Dropdown } from "../components/ui/dropdown";
import { Field } from "../components/ui/field";
import { showToast } from "../components/ui/toast";
import { apiMessage } from "./format";
import { useArtifactPicker } from "./workspace/data";

const KIND_LABEL: Record<string, string> = { file: "File", card: "Memory card", task: "Task", project: "Project", folder: "Folder" };

/** The verb of a typed link, as the sentence about the file reads it. */
const VERB: Record<string, string> = { amends: "amends", depends_on: "depends on", implements: "implements", decides: "decides", contradicts: "contradicts", see_also: "points to" };
const TYPED: ReadonlySet<string> = new Set(TYPED_RELATIONS.map((relation) => relation.value));

/** What the thing is, and how it relates: the words come from the relation and which way it points. */
function describe(connection: Connection): string {
  const from = connection.direction === "from";
  switch (connection.relation) {
    case "cites": return from ? "cites this file" : "is cited here";
    case "links_to": return from ? "links to this file" : "is linked from this file";
    case "mentions": return from ? "names this file" : "is named here";
    case "superseded_by": return from ? "was replaced by this file" : "replaces this file";
    case "references": return from ? "refers to this file" : "is referred to here";
    default: return VERB[connection.relation] ? (from ? `${VERB[connection.relation]} this file` : `this file ${VERB[connection.relation]} it`) : connection.relation.replace(/_/g, " ");
  }
}

/** Everything a file is connected to, from the one model of relations (V0.11.293): memory cards that cite it, documents that
 *  link to it, the tasks and projects that refer to it, the files that replace it or that it replaces, and the links a person
 *  stated (V0.11.296). Shown when there is something to show, or when the person can link the file to another. */
export function ArtifactConnectionsPanel({ accessToken, workspaceId, artifactId, canWrite, onOpenArtifact }: {
  accessToken: string;
  workspaceId: string;
  artifactId: string;
  canWrite: boolean;
  onOpenArtifact: (artifactId: string) => void;
}) {
  const [connections, setConnections] = useServerState<Connection[]>({
    key: workspaceKeys.connections(workspaceId, "file", artifactId), fetch: () => getSharedConnections(accessToken, workspaceId, "file", artifactId), initial: [],
  });
  const [linking, setLinking] = useState(false);
  const [relation, setRelation] = useState<string>("see_also");
  const [target, setTarget] = useState("");
  const [busy, setBusy] = useState(false);
  const picker = useArtifactPicker(accessToken, workspaceId, linking);
  // What names or links to this file is listed by Linked from and Mentioned in, just above.
  const listed = connections.filter((connection) => !(connection.direction === "from" && (connection.relation === "links_to" || connection.relation === "mentions")));
  if (!listed.length && !canWrite) return null;

  async function save() {
    if (!target) return;
    setBusy(true);
    try {
      setConnections(await addSharedTypedLink(accessToken, workspaceId, { from_kind: "file", from_id: artifactId, to_kind: "file", to_id: target, relation }));
      setLinking(false);
      setTarget("");
      showToast("success", "Linked.");
    } catch (error) {
      showToast("error", apiMessage(error, "The link could not be saved."));
    } finally {
      setBusy(false);
    }
  }

  async function remove(connection: Connection) {
    const outgoing = connection.direction === "to";
    const ends = { from_kind: outgoing ? "file" : connection.kind, from_id: outgoing ? artifactId : connection.id, to_kind: outgoing ? connection.kind : "file", to_id: outgoing ? connection.id : artifactId, relation: connection.relation };
    try {
      await removeSharedTypedLink(accessToken, workspaceId, ends);
      setConnections(await getSharedConnections(accessToken, workspaceId, "file", artifactId));
    } catch (error) {
      showToast("error", apiMessage(error, "The link could not be removed."));
    }
  }

  return <section className="shared-record-panel">
    <h2>Connections</h2>
    <p className="shared-muted-copy">What cites, links to, replaces or refers to this file.</p>
    {listed.length ? <ul className="rm-mention-links">
      {listed.map((connection) => <li key={`${connection.relation}-${connection.direction}-${connection.kind}-${connection.id}`}>
        {connection.kind === "file"
          ? <button className="rm-map-link" onClick={() => onOpenArtifact(connection.id)} type="button">{connection.title}</button>
          : <strong>{connection.title}</strong>}
        <span className="rm-map-muted"> · {KIND_LABEL[connection.kind] ?? connection.kind} · {describe(connection)}{connection.origin === "text" ? " (from its text)" : ""}</span>
        {canWrite && connection.origin === "stated" && TYPED.has(connection.relation) && (connection.kind === "file" || connection.kind === "card")
          ? <Button aria-label={`Remove the link to ${connection.title}`} onClick={() => void remove(connection)} type="button" variant="secondary">Remove</Button> : null}
      </li>)}
    </ul> : <p className="shared-muted-copy">Nothing is connected to this file yet.</p>}
    {canWrite ? <Button onClick={() => setLinking(true)} type="button" variant="secondary">Link to…</Button> : null}
    <Dialog
      description="Say how this file relates to another. Replacing a file marks the other one as superseded."
      footer={<><Button onClick={() => setLinking(false)} type="button" variant="secondary">Cancel</Button><Button busy={busy} disabled={!target} type="submit" variant="main">Save link</Button></>}
      onClose={() => setLinking(false)}
      onSubmit={() => void save()}
      open={linking}
      size="md"
      title="Link to…"
    >
      <Field label="This file">{(control) => <Dropdown id={control.id} onValueChange={setRelation} options={TYPED_RELATIONS.map((item) => ({ label: item.label, value: item.value }))} value={relation} />}</Field>
      <Field label="File">{(control) => <Combobox aria-label="File to link" emptyLabel="No file matches" id={control.id} onSearch={picker.search} onValueChange={setTarget} options={picker.files.filter((file) => file.id !== artifactId).map((file) => ({ label: file.title, value: file.id }))} placeholder="Choose a file" value={target} />}</Field>
    </Dialog>
  </section>;
}
