import { accountKeys } from "../lib/queryClient";
import { useErrorToast } from "../lib/useErrorToast";
import { useServerState } from "../lib/useServerState";
import { useState } from "react";
import { BrainIcon as Brain, PencilIcon as Pencil, TrashIcon as Trash } from "@phosphor-icons/react";
import type { PersonalMemory } from "../generated/domain";
import { addPersonalMemory, deleteAllPersonalMemory, deletePersonalMemory, exportPersonalMemory, getPersonalMemory, setPersonalMemoryEnabled, updatePersonalMemory } from "../lib/sharedApi";
import { apiMessage } from "../web/format";
import { Button } from "./ui/button";
import { ConfirmDialog } from "./ui/confirm-dialog";
import { saveBlob } from "../lib/saveBlob";
import { Checkbox } from "./ui/checkbox";
import { Field } from "./ui/field";
import { ICON_SIZE } from "./ui/icon";
import { Input } from "./ui/input";
import { PanelHeading } from "./ui/panel-heading";
import { showToast } from "./ui/toast";
import { ASSISTANT_NAME } from "../lib/assistantName";
import { PERSONAL_MEMORY_CHARS } from "../lib/limits";

/** What CAIRN remembers about the person (V0.9.51): their entries to read, add, edit and delete, and a switch. It is read into their own requests only. */
export function PersonalMemoryPanel({ accessToken }: { accessToken: string }) {
  const [memory, , query] = useServerState<PersonalMemory | null>({ key: accountKeys.personalMemory(), fetch: () => getPersonalMemory(accessToken), initial: null, staleTime: 0 });
  useErrorToast(query.error, `What ${ASSISTANT_NAME} remembers about you could not be loaded.`);
  const [draft, setDraft] = useState("");
  const [editing, setEditing] = useState<{ id: string; text: string } | null>(null);
  const [busy, setBusy] = useState(false);
  const [clearing, setClearing] = useState(false);

  const load = () => query.refetch();

  async function act(work: () => Promise<unknown>, failure: string) {
    setBusy(true);
    try { await work(); await load(); }
    catch (error) { showToast("error", apiMessage(error, failure)); }
    finally { setBusy(false); }
  }

  return <section className="shared-profile-panel" id="cairn-memory">
    <PanelHeading description={memory ? `${memory.entries.length} of 40` : undefined} icon={Brain} title={`${ASSISTANT_NAME} memory`} />
    <p className="shared-muted-copy">What {ASSISTANT_NAME} remembers about you. Used only in your own requests, and added only when you confirm it in a chat.</p>
    {memory ? <>
      <Checkbox checked={memory.enabled} disabled={busy} label={`Let ${ASSISTANT_NAME} remember things about me`} onCheckedChange={(enabled) => void act(() => setPersonalMemoryEnabled(accessToken, enabled), "The setting could not be saved.")} />
      {memory.entries.length ? <ul className="shared-personal-memory">{memory.entries.map((entry) => <li key={entry.id}>
        {editing?.id === entry.id
          ? <form onSubmit={(event) => { event.preventDefault(); void act(async () => { await updatePersonalMemory(accessToken, entry.id, editing.text); setEditing(null); }, "The entry could not be saved."); }}>
              <Field label="Entry"><Input maxLength={PERSONAL_MEMORY_CHARS} onChange={(event) => setEditing({ id: entry.id, text: event.target.value })} value={editing.text} /></Field>
              <Button busy={busy} type="submit" variant="main">Save entry</Button> <Button disabled={busy} onClick={() => setEditing(null)} type="button" variant="secondary">Cancel</Button>
            </form>
          : <><span>{entry.text}</span>
              <Button aria-label={`Edit "${entry.text}"`} disabled={busy} onClick={() => setEditing({ id: entry.id, text: entry.text })} type="button" variant="secondary"><Pencil size={ICON_SIZE.sm} /></Button>
              <Button aria-label={`Delete "${entry.text}"`} disabled={busy} onClick={() => void act(() => deletePersonalMemory(accessToken, entry.id), "The entry could not be deleted.")} type="button" variant="secondary"><Trash size={ICON_SIZE.sm} /></Button></>}
      </li>)}</ul> : <p className="shared-muted-copy">Nothing yet. Say “remember that I prefer answers in French” to {ASSISTANT_NAME}, or add something here.</p>}
      <div>
        <Button disabled={busy || memory.entries.length === 0} onClick={() => void act(async () => { const data = await exportPersonalMemory(accessToken); if (await saveBlob(new Blob([JSON.stringify(data, null, 2)], { type: "application/json" }), "cairn-memory.json")) showToast("success", "Memory exported."); }, "Your memory could not be exported.")} type="button" variant="secondary">Export</Button>{" "}
        <Button disabled={busy || memory.entries.length === 0} onClick={() => setClearing(true)} type="button" variant="secondary"><Trash size={ICON_SIZE.md} /> Delete everything</Button>
      </div>
      <ConfirmDialog action="Delete everything" danger description="Every entry CAIRN remembers about you is deleted. This cannot be undone." onCancel={() => setClearing(false)} onConfirm={() => { setClearing(false); void act(async () => { const result = await deleteAllPersonalMemory(accessToken); showToast("success", `${result.deleted} ${result.deleted === 1 ? "entry was" : "entries were"} deleted.`); }, "Your memory could not be deleted."); }} open={clearing} title="Delete everything CAIRN remembers about you?" />
      <form onSubmit={(event) => { event.preventDefault(); if (!draft.trim()) return; void act(async () => { await addPersonalMemory(accessToken, draft); setDraft(""); }, "That could not be added."); }}>
        <Field label="Add something"><Input maxLength={PERSONAL_MEMORY_CHARS} onChange={(event) => setDraft(event.target.value)} placeholder="For example: I work on the billing project" value={draft} /></Field>
        <Button busy={busy} type="submit" variant="secondary">Add</Button>
      </form>
    </> : null}
  </section>;
}
