// Backups on this computer, in the personal edition (V0.11.256): where they go, the key, and putting one back.
import { useCallback, useEffect, useState } from "react";
import { localBackups, localServer, type LocalBackupsInfo } from "../lib/desktop";
import { backupTime } from "../lib/backupName";
import { Button } from "./ui/button";
import { Dialog, DialogCancel } from "./ui/dialog";
import { Field } from "./ui/field";
import { Input } from "./ui/input";
import { showToast } from "./ui/toast";

const reason = (error: unknown, otherwise: string) => (typeof error === "string" ? error : otherwise);

export function LocalBackups({ onClose, open }: { onClose: () => void; open: boolean }) {
  const [info, setInfo] = useState<LocalBackupsInfo | null>(null);
  const [chosen, setChosen] = useState<string | null>(null);
  const [key, setKey] = useState("");
  const [restored, setRestored] = useState<string | null>(null);
  const [busy, setBusy] = useState(false);
  const load = useCallback(async () => {
    try { setInfo(await localBackups.info()); }
    catch (error) { showToast("error", reason(error, "The backups could not be listed.")); }
  }, []);
  useEffect(() => { void load(); }, [load, open]);
  if (!info) return null;

  async function saveKey() {
    try {
      if (!(await localBackups.exportKey())) return;
      showToast("success", "Key saved. Keep it somewhere other than your backups.");
      await load();
    } catch (error) { showToast("error", reason(error, "The key could not be saved.")); }
  }

  async function understood() {
    await localBackups.keyTold().catch(() => undefined);
    await load();
  }

  async function chooseFolder() {
    try {
      // The server stopped to take the new folder; loading again starts it.
      if (await localBackups.chooseFolder()) window.location.reload();
    } catch (error) { showToast("error", reason(error, "That folder cannot be used.")); }
  }

  async function restore() {
    if (!chosen) return;
    setBusy(true);
    try {
      setRestored(await localBackups.restore(chosen, key.trim() || null));
      setChosen(null);
    } catch (error) {
      showToast("error", reason(error, "The backup could not be restored."));
      // Nothing changed: the server starts again on the data it had.
      await localServer.start().catch(() => undefined);
    } finally {
      setBusy(false);
    }
  }

  if (restored) {
    return (
      <Dialog description={restored} footer={<Button onClick={() => window.location.reload()} type="button" variant="main">Open RepoMemo</Button>} onClose={() => window.location.reload()} open title="Backup restored" />
    );
  }

  if (chosen) {
    return (
      <Dialog description={`Your work goes back to how it was on ${backupTime(chosen)}. What you have now is kept in a folder beside it.`} footer={<><DialogCancel onClick={() => setChosen(null)} /><Button busy={busy} onClick={() => void restore()} type="button" variant="main">Restore</Button></>} onClose={() => { if (!busy) setChosen(null); }} open title="Restore this backup?">
        <Field hint="Only for a backup made on another computer." label="Backup key"><Input autoComplete="off" onChange={(event) => setKey(event.target.value)} type="password" value={key} /></Field>
      </Dialog>
    );
  }

  return (
    <>
      <Dialog description="A backup is made every day, and the last 14 are kept." footer={<DialogCancel label="Close" onClick={onClose} />} onClose={onClose} open={open} title="Backups on this computer">
        <p className="shared-muted-copy">{info.missing ? "The folder you chose is not there. Backups go to " : "Backups go to "}{info.folder}</p>
        <p>
          <Button onClick={() => void chooseFolder()} type="button" variant="secondary">Choose folder…</Button>{" "}
          <Button onClick={() => void saveKey()} type="button" variant="secondary">Save the key…</Button>
        </p>
        {info.backups.length === 0 ? <p className="shared-muted-copy">No backup yet.</p> : info.backups.map((name) => (
          <p key={name}>{backupTime(name)}{" "}<Button onClick={() => { setKey(""); setChosen(name); }} type="button" variant="secondary">Restore…</Button></p>
        ))}
      </Dialog>
      <Dialog description="Your daily backups cannot be read without their key, and only this computer has it. Save a copy somewhere safe." footer={<><Button onClick={() => void understood()} type="button" variant="secondary">Not now</Button><Button onClick={() => void saveKey()} type="button" variant="main">Save the key…</Button></>} onClose={() => void understood()} open={!info.key_told} title="Keep your backup key" />
    </>
  );
}
