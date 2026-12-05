import { Devices } from "@phosphor-icons/react";
import { useCallback, useEffect, useState } from "react";
import { endSharedSession, listSharedSessions, type SignedInSession } from "../lib/sharedApi";
import { apiMessage, formatTime } from "../web/format";
import { Button } from "./ui/button";
import { useConfirm } from "./ui/confirm-dialog";
import { PanelHeading } from "./ui/panel-heading";
import { showToast } from "./ui/toast";

/** One session in words. Which program or machine it is was never recorded, so it is named by when it was used. */
export function sessionWords(session: SignedInSession): string {
  return `${session.current ? "This browser. " : ""}Last renewed ${formatTime(session.renewed_at)}; ends ${formatTime(session.expires_at)} unless used.`;
}

/** Profile › Signed-in devices (V0.11.37): the person's sessions, and ending one of the others. */
export function SessionsPanel({ accessToken }: { accessToken: string }) {
  const confirm = useConfirm();
  const [sessions, setSessions] = useState<SignedInSession[]>([]);
  const [busy, setBusy] = useState(false);
  const load = useCallback(async () => {
    try { setSessions(await listSharedSessions(accessToken)); } catch (error) { showToast("error", apiMessage(error, "Your sessions could not be listed.")); }
  }, [accessToken]);
  useEffect(() => { void load(); }, [load]);

  async function end(session: SignedInSession) {
    if (!(await confirm({ action: "End session", danger: true, description: "That device is signed out the next time it renews, within about fifteen minutes. Your other sessions stay.", title: "End this session?" }))) return;
    setBusy(true);
    try { await endSharedSession(accessToken, session.id); await load(); showToast("success", "Session ended."); } catch (error) { showToast("error", apiMessage(error, "The session could not be ended.")); } finally { setBusy(false); }
  }

  return (
    <section className="shared-record-panel">
      <PanelHeading description={<>{sessions.length} signed in</>} icon={Devices} title="Signed-in devices" />
      <ul className="shared-task-references">{sessions.map((session) => (
        <li key={session.id}>
          <span>{sessionWords(session)}</span>
          {!session.current ? <Button disabled={busy} onClick={() => void end(session)} type="button" variant="secondary">End</Button> : null}
        </li>
      ))}</ul>
    </section>
  );
}
