import { useState } from "react";
import { Badge } from "../components/ui/badge";
import { Button } from "../components/ui/button";
import { showToast } from "../components/ui/toast";
import { invalidateKeys, workspaceKeys } from "../lib/queryClient";
import { getSharedArtifactDecision, setSharedArtifactDecision } from "../lib/sharedApi";
import { useServerState } from "../lib/useServerState";
import type { DecisionRecord } from "../types";
import { apiMessage } from "./format";

/**
 * What a decision file says as a decision (V0.11.299): its status, day and deciders, and for a writer the way to accept or reject
 * a proposed one. Accepting is a change of the workspace's activity under the person's name. A file that holds no record shows nothing.
 */
export function ArtifactDecisionRow({ accessToken, artifactId, canWrite, workspaceId }: { accessToken: string; artifactId: string; canWrite: boolean; workspaceId: string }) {
  const [record, setRecord] = useServerState<DecisionRecord | null>({
    key: ["artifact", artifactId, "decision"], fetch: () => getSharedArtifactDecision(accessToken, artifactId), initial: null,
  });
  const [busy, setBusy] = useState(false);
  if (!record) return null;

  async function decide(status: "accepted" | "rejected") {
    if (!record) return;
    setBusy(true);
    try {
      setRecord(await setSharedArtifactDecision(accessToken, artifactId, { status, decided_on: new Date().toISOString().slice(0, 10), deciders: record.deciders }));
      await invalidateKeys([workspaceKeys.decisions(workspaceId)]);
      showToast("success", status === "accepted" ? "Decision accepted." : "Decision rejected.");
    } catch (error) {
      showToast("error", apiMessage(error, "The decision could not be changed."));
    } finally {
      setBusy(false);
    }
  }

  return <div><dt>Decision</dt><dd>
    <Badge tone={record.status === "accepted" ? "success" : record.status === "rejected" ? "danger" : record.status === "superseded" ? "warning" : "info"}>{record.status}</Badge>
    {record.decided_on ? <span className="shared-muted-copy">{record.decided_on}</span> : null}
    {record.deciders.length ? <span className="shared-muted-copy">by {record.deciders.join(", ")}</span> : null}
    {canWrite && record.status === "proposed" ? <>
      <Button busy={busy} onClick={() => void decide("accepted")} type="button" variant="secondary">Accept</Button>
      <Button disabled={busy} onClick={() => void decide("rejected")} type="button" variant="secondary">Reject</Button>
    </> : null}
  </dd></div>;
}
