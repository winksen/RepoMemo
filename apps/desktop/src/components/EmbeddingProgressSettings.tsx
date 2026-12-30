import { useState } from "react";
import { GaugeIcon as Gauge } from "@phosphor-icons/react";
import { workspaceKeys } from "../lib/queryClient";
import { getSharedEmbeddingProgress, stopSharedEmbedding } from "../lib/sharedApi";
import { useErrorToast } from "../lib/useErrorToast";
import { useServerState } from "../lib/useServerState";
import type { EmbeddingProgress } from "../types";
import { apiMessage } from "../web/format";
import { Button } from "./ui/button";
import { PanelHeading } from "./ui/panel-heading";
import { showToast } from "./ui/toast";

/** What is left to embed, and how long it takes at the pace of the last ten minutes. */
export function progressText({ embedded, total, per_minute: pace, stopped }: EmbeddingProgress) {
  const left = total - embedded;
  const done = `${embedded.toLocaleString()} of ${total.toLocaleString()} passages can be found by meaning`;
  if (left <= 0) return `${done}.`;
  if (stopped) return `${done}. Stopped.`;
  if (!pace) return `${done}. Waiting for its turn.`;
  const minutes = Math.ceil(left / pace);
  return `${done}. ${pace.toLocaleString()} a minute, about ${minutes < 90 ? `${minutes} min` : `${Math.round(minutes / 60)} h`} left.`;
}

/** How far search by meaning is with the passages of the workspace (V0.14.108). */
export function EmbeddingProgressSettings({ accessToken, workspaceId }: { accessToken: string; workspaceId: string }) {
  const [progress, setProgress, state] = useServerState<EmbeddingProgress | null>({
    key: workspaceKeys.embedding(workspaceId), fetch: () => getSharedEmbeddingProgress(accessToken, workspaceId), initial: null,
    refetchInterval: (now) => (now && now.configured && !now.stopped && now.embedded < now.total ? 5_000 : false),
  });
  useErrorToast(state.error, "The progress of search by meaning could not be read.");
  const [busy, setBusy] = useState(false);
  if (!progress?.configured) return null;

  async function stop(stopped: boolean) {
    setBusy(true);
    try {
      setProgress(await stopSharedEmbedding(accessToken, workspaceId, stopped));
    } catch (error) {
      showToast("error", apiMessage(error, "That could not be done."));
    } finally { setBusy(false); }
  }

  return (
    <section className="shared-settings-group">
      <PanelHeading description="Passages get their vectors in the background" icon={Gauge} title="Search by meaning" />
      <p className="shared-muted-copy" role="status">{progressText(progress)}</p>
      {progress.stopped || progress.embedded < progress.total ? <Button busy={busy} onClick={() => void stop(!progress.stopped)} type="button" variant="secondary">{progress.stopped ? "Continue" : "Stop"}</Button> : null}
    </section>
  );
}
