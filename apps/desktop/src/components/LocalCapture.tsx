// Capture, from the tray of the personal edition (V0.11.257): a note into a workspace's Inbox folder.
import { useEffect, useState, type FormEvent } from "react";
import { appTray } from "../lib/desktop";
import { captureTitle, lastUsedFirst } from "../lib/capture";
import { createSharedFolder, createSharedTextArtifact, listSharedFolders } from "../lib/sharedApi";
import { useLocalMode } from "../lib/useLocalMode";
import type { SharedWorkspace } from "../types";
import { apiMessage } from "../web/format";
import { Button } from "./ui/button";
import { Dialog, DialogCancel } from "./ui/dialog";
import { Dropdown } from "./ui/dropdown";
import { Field } from "./ui/field";
import { Textarea } from "./ui/textarea";
import { showToast } from "./ui/toast";

const LAST_WORKSPACE = "repomemo.capture.workspace";
const INBOX = "Inbox";

export function LocalCapture({ accessToken, workspaces }: { accessToken: string; workspaces: SharedWorkspace[] }) {
  const local = useLocalMode();
  const [open, setOpen] = useState(false);
  const [text, setText] = useState("");
  const [chosen, setChosen] = useState("");
  const [busy, setBusy] = useState(false);

  useEffect(() => {
    if (!local) return;
    let cancelled = false;
    let stop: (() => void) | undefined;
    appTray.onCapture(() => {
      setOpen(true);
      // What was just copied is usually what is to be kept. A refusal leaves the box empty.
      Promise.resolve()
        .then(() => navigator.clipboard.readText())
        .then((held) => { if (held.trim()) setText((current) => current || held); }, () => undefined);
    }).then((remove) => { if (cancelled) remove(); else stop = remove; }, () => undefined);
    return () => { cancelled = true; stop?.(); };
  }, [local]);

  if (!open) return null;
  const ordered = lastUsedFirst(workspaces, (item) => item.workspace.id, localStorage.getItem(LAST_WORKSPACE));
  const target = ordered.find((item) => item.workspace.id === chosen) ?? ordered[0];

  async function save(event: FormEvent<HTMLFormElement>) {
    event.preventDefault();
    if (!target || !text.trim()) return;
    setBusy(true);
    try {
      const id = target.workspace.id;
      const folders = await listSharedFolders(accessToken, id);
      const inbox = folders.find((folder) => folder.parent_id === null && folder.name.toLowerCase() === INBOX.toLowerCase())
        ?? (await createSharedFolder(accessToken, id, { name: INBOX, parentId: null }));
      await createSharedTextArtifact(accessToken, id, { title: captureTitle(text), content: text, folder_id: inbox.id });
      localStorage.setItem(LAST_WORKSPACE, id);
      showToast("success", `Saved to ${target.workspace.name}, in ${INBOX}.`);
      setText("");
      setOpen(false);
    } catch (error) {
      showToast("error", apiMessage(error, "The note could not be saved."));
    } finally {
      setBusy(false);
    }
  }

  return (
    <Dialog footer={<><DialogCancel onClick={() => setOpen(false)} /><Button busy={busy} disabled={!target || !text.trim()} form="rm-capture" type="submit" variant="main">Save note</Button></>} onClose={() => setOpen(false)} open title="Capture">
      {target ? (
        <form id="rm-capture" onSubmit={save}>
          <Field label="Note" required><Textarea autoFocus onChange={(event) => setText(event.target.value)} rows={6} value={text} /></Field>
          <Field label="Workspace"><Dropdown aria-label="Workspace to save the note in" onValueChange={setChosen} options={ordered.map((item) => ({ label: item.workspace.name, value: item.workspace.id }))} value={target.workspace.id} /></Field>
        </form>
      ) : <p className="shared-muted-copy">Make a workspace first.</p>}
    </Dialog>
  );
}
