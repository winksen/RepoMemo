import { useMemo } from "react";
import { WarningCircleIcon as WarningCircle } from "@phosphor-icons/react";
import type { IndexingJobStatus } from "../../types";
import { Button } from "../../components/ui/button";
import { ICON_SIZE } from "../../components/ui/icon";
import { showToast } from "../../components/ui/toast";
import { cancelSharedJob } from "../../lib/sharedApi";
import { formatNumber } from "../../lib/locale";
import { JOB_KIND_LABEL, JOB_STAGE_LABEL } from "../constants";
import { apiMessage } from "../format";
import { useArtifacts, useIndexFailures } from "./data";
import type { LiveWorkspace } from "./useLiveWorkspace";

/** Progress of background work, shown above the evidence ledger. Per-file indexing shows on each file; longer jobs get a row. */
export function LiveStatus({ accessToken, canWrite, live, workspaceId }: { accessToken: string; canWrite: boolean; live: LiveWorkspace; workspaceId: string }) {
  const [artifacts] = useArtifacts(accessToken, workspaceId);
  const [failures] = useIndexFailures(accessToken, workspaceId);
  const waiting = useMemo(() => artifacts.filter((artifact) => !artifact.repository_id && !artifact.indexed_at && !failures[artifact.id]).length, [artifacts, failures]);
  const jobs = useMemo(() => Object.values(live.jobs).filter((job) => job.kind && job.kind !== "indexing").sort((a, b) => a.created_at.localeCompare(b.created_at)), [live.jobs]);

  async function stop(job: IndexingJobStatus) {
    try {
      await cancelSharedJob(accessToken, job.id);
      live.markStopping(job.id);
      showToast("success", "Stopping. The job ends after its current step.");
    } catch (error) { showToast("error", apiMessage(error)); }
  }

  if (!waiting && !jobs.length) return null;
  return <section aria-label="Background work" aria-live="polite" className="shared-live-status">
    {waiting ? <div className="shared-live-row">
      {live.indexingStalled ? <WarningCircle size={ICON_SIZE.sm} /> : <span aria-hidden="true" className="rm-indexing"><i /><i /><i /></span>}
      <span>{live.indexingStalled ? `${waiting} ${waiting === 1 ? "file is" : "files are"} not indexed yet. The server retries them later.` : `Indexing ${waiting} ${waiting === 1 ? "file" : "files"}…`}</span>
      {live.isLive ? null : <small>Live updates unavailable · checking every few seconds</small>}
    </div> : null}
    {jobs.map((job) => <JobRow canStop={canWrite} job={job} key={job.id} onStop={() => void stop(job)} />)}
  </section>;
}

function JobRow({ canStop, job, onStop }: { canStop: boolean; job: IndexingJobStatus; onStop: () => void }) {
  const label = JOB_KIND_LABEL[job.kind ?? ""];
  const progress = job.progress_total ? Math.min(100, Math.round((job.progress_current / job.progress_total) * 100)) : undefined;
  return <div className="rm-repo-progress shared-live-job" role="status">
    <div>
      <span>{label ?? job.kind} · {JOB_STAGE_LABEL[job.stage] ?? job.stage.replace(/_/g, " ")}</span>
      <span>{job.progress_total ? `${formatNumber(job.progress_current)} / ${formatNumber(job.progress_total)}` : ""}</span>
    </div>
    <div className="shared-live-job-bar">
      <progress aria-label={label ?? "Job progress"} max={100} value={progress} />
      {canStop ? <Button disabled={job.cancel_requested} onClick={onStop} type="button" variant="secondary">{job.cancel_requested ? "Stopping…" : "Stop"}</Button> : null}
    </div>
  </div>;
}
