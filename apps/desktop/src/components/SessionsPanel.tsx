import { accountKeys } from "../lib/queryClient";
import { useErrorToast } from "../lib/useErrorToast";
import { useServerState } from "../lib/useServerState";
import { DevicesIcon as Devices } from "@phosphor-icons/react";
import { useState } from "react";
import { endSharedSession, listSharedSessions, type SignedInSession } from "../lib/sharedApi";
import { apiMessage, formatTime } from "../web/format";
import { Badge } from "./ui/badge";
import { DataTable } from "./blocks";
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
  const [sessions, , query] = useServerState<SignedInSession[]>({ key: accountKeys.sessions(), fetch: () => listSharedSessions(accessToken), initial: [], staleTime: 0 });
  useErrorToast(query.error, "Your sessions could not be listed.");
  const [busy, setBusy] = useState(false);
  const load = () => query.refetch();

  async function end(session: SignedInSession) {
    if (!(await confirm({ action: "End session", danger: true, description: "That device cannot renew its session any more. What it already holds keeps working until it lapses: up to an hour unless your administrator set another time. Your other sessions stay.", title: "End this session?" }))) return;
    setBusy(true);
    try { await endSharedSession(accessToken, session.id); await load(); showToast("success", "Session ended."); } catch (error) { showToast("error", apiMessage(error, "The session could not be ended.")); } finally { setBusy(false); }
  }

  return (
    <section className="shared-record-panel">
      <PanelHeading description={<>{sessions.length} signed in</>} icon={Devices} title="Signed-in devices" />
      {/* A table sorted by date, ending one from its menu (V0.11.353). */}
      <DataTable
        actions={(session) => session.current || busy ? null : [{ destructive: true, label: "End session", onSelect: () => void end(session) }]}
        actionsLabel={() => "Session actions"}
        columns={[
          { header: "Session", key: "session", render: (session) => session.current ? <Badge tone="success">This browser</Badge> : "Another browser or device", rowHeader: true },
          { compare: (left, right) => left.renewed_at.localeCompare(right.renewed_at), header: "Last renewed", key: "renewed", render: (session) => formatTime(session.renewed_at) },
          { compare: (left, right) => left.expires_at.localeCompare(right.expires_at), header: "Ends unless used", key: "expires", render: (session) => formatTime(session.expires_at) },
        ]}
        empty={{ title: "No sessions" }}
        rowKey={(session) => String(session.id)}
        rows={sessions}
      />
    </section>
  );
}
