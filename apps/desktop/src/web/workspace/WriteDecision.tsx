import { useState } from "react";
import { Button } from "../../components/ui/button";
import { Dialog, DialogCancel } from "../../components/ui/dialog";
import { Field } from "../../components/ui/field";
import { Input } from "../../components/ui/input";
import { showToast } from "../../components/ui/toast";
import { createSharedFolder, createSharedTextArtifact, listSharedFolders, setSharedArtifactDecision } from "../../lib/sharedApi";
import { apiMessage } from "../format";
import { RichNoteEditor } from "../lazy";

/** The sections of a decision record. The words are headings only: nothing is left to delete. */
export const DECISION_TEMPLATE = "## Context\n\n\n## Decision\n\n\n## Consequences\n\n\n## Alternatives\n\n";

/** The file a decision is stored as: front matter that makes it a proposed decision, the title, then what was written. */
export function decisionDocument(title: string, body: string, today: string): string {
  return `---\ntype: decision\nstatus: proposed\ndate: ${today}\n---\n\n# ${title.trim()}\n\n${body.trim()}\n`;
}

/**
 * Write a decision (V0.11.299): the note editor opens with the sections of a decision record. It is saved in the workspace's
 * `decisions` folder, which is made when it is missing, as a decision with the status proposed.
 */
export function WriteDecisionDialog({ accessToken, onClose, onSaved, open, workspaceId }: {
  accessToken: string;
  onClose: () => void;
  onSaved: (artifactId: string) => void;
  open: boolean;
  workspaceId: string;
}) {
  const [title, setTitle] = useState("");
  const [body, setBody] = useState(DECISION_TEMPLATE);
  const [busy, setBusy] = useState(false);

  async function save() {
    setBusy(true);
    try {
      const folders = await listSharedFolders(accessToken, workspaceId);
      const folder = folders.find((entry) => entry.parent_id === null && entry.name.toLowerCase() === "decisions")
        ?? await createSharedFolder(accessToken, workspaceId, { name: "decisions", parentId: null });
      const today = new Date().toISOString().slice(0, 10);
      const made = await createSharedTextArtifact(accessToken, workspaceId, { title: title.trim(), content: decisionDocument(title, body, today), language: "Note", folder_id: folder.id });
      await setSharedArtifactDecision(accessToken, made.id, { status: "proposed", decided_on: today, deciders: [] });
      showToast("success", "Decision saved as proposed.");
      setTitle("");
      setBody(DECISION_TEMPLATE);
      onSaved(made.id);
    } catch (error) {
      showToast("error", apiMessage(error, "The decision could not be saved."));
    } finally {
      setBusy(false);
    }
  }

  return <Dialog
    description="It is saved in the decisions folder as a proposed decision. Accept it from its page when the team has decided."
    footer={<><DialogCancel onClick={onClose} /><Button busy={busy} disabled={!title.trim()} type="submit" variant="main">Save decision</Button></>}
    onClose={onClose}
    onSubmit={() => void save()}
    open={open}
    size="lg"
    title="Write a decision"
  >
    <Field label="Title" required><Input maxLength={120} onChange={(event) => setTitle(event.target.value)} value={title} /></Field>
    <RichNoteEditor onChange={setBody} placeholder="What was decided, and why" value={body} />
  </Dialog>;
}
