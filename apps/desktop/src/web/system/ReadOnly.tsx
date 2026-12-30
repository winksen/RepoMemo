import { useState, type FormEvent } from "react";
import { LockKeyIcon as LockKey } from "@phosphor-icons/react";
import { useReadOnlyMode } from "../../components/ReadOnlyNotice";
import { Button } from "../../components/ui/button";
import { Field } from "../../components/ui/field";
import { Input } from "../../components/ui/input";
import { PanelHeading } from "../../components/ui/panel-heading";
import { showToast } from "../../components/ui/toast";
import { setReadOnlyMode, type ReadOnlyMode } from "../../lib/sharedApi";
import { apiMessage } from "../format";

/** Turns read-only mode on for a move or a repair, and off again. */
export function ReadOnlyPanel({ accessToken }: { accessToken: string }) {
  const [mode, setMode] = useReadOnlyMode();
  const [reason, setReason] = useState("");
  const [until, setUntil] = useState("");
  const [busy, setBusy] = useState(false);

  async function change(next: ReadOnlyMode | null) {
    setBusy(true);
    try {
      setMode((await setReadOnlyMode(accessToken, next)).read_only);
      showToast("success", next ? "The server is read-only. Reading and searching go on." : "Changes can be made again.");
    } catch (error) {
      showToast("error", apiMessage(error, "Read-only mode could not be changed."));
    } finally {
      setBusy(false);
    }
  }
  function turnOn(event: FormEvent) {
    event.preventDefault();
    void change({ reason: reason.trim(), until: until ? new Date(until).toISOString() : null });
  }

  return <section className="shared-settings-group">
    <PanelHeading description={mode ? "on" : "off"} icon={LockKey} title="Read-only mode" />
    <p className="shared-muted-copy">For a move or a repair: people read and search, changes are refused with your reason, and background work waits.</p>
    {mode ? <div><Button busy={busy} onClick={() => void change(null)} type="button" variant="main">Turn read-only mode off</Button></div> : <form className="rm-mail-form" onSubmit={turnOn}>
      <Field label="Reason" hint="Everyone reads it on every page."><Input maxLength={300} onChange={(event) => setReason(event.target.value)} required value={reason} /></Field>
      <Field label="Expected end" optional width="medium"><Input onChange={(event) => setUntil(event.target.value)} type="datetime-local" value={until} /></Field>
      <div><Button busy={busy} type="submit" variant="secondary">Turn read-only mode on</Button></div>
    </form>}
  </section>;
}
