import { useState } from "react";
import { Toolbar } from "../../components/ui/toolbar";
import { useAddressState } from "../../lib/useAddressState";
import { PulseIcon as Activity } from "@phosphor-icons/react";
import { cancelSharedJob, getSystemOverview, listSystemJobsPage, retrySystemJob } from "../../lib/sharedApi";
import type { MaintenanceStatus, SystemJob, SystemOverview } from "../../types";
import { Button } from "../../components/ui/button";
import { Table } from "../../components/ui/table";
import { Pagination } from "../../components/ui/pagination";
import { PanelHeading } from "../../components/ui/panel-heading";
import { Dropdown } from "../../components/ui/dropdown";
import { EmptyState } from "../../components/ui/empty-state";
import { Field } from "../../components/ui/field";
import { SkeletonTable } from "../../components/ui/skeleton";
import { showToast } from "../../components/ui/toast";
import { useLiveEventHub, useLiveEvents } from "../../lib/liveEvents";
import { apiMessage, formatTime } from "../format";
import { useSystemData, count, RefreshButton } from "./shared";
import { MaintenancePanel } from "./Maintenance";
import { ScheduledPanel } from "./Scheduled";
import { BackupsPanel } from "./Backups";
import { systemKeys, invalidateKeys } from "../../lib/queryClient";
import { useServerState } from "../../lib/useServerState";

/** How long a job of a kind usually takes, in words. */
export function medianText(seconds: number | null): string {
  if (seconds === null) return "—";
  if (seconds < 1) return "under a second";
  return seconds < 90 ? `${count(Math.round(seconds))} seconds` : `${count(Math.round(seconds / 60))} minutes`;
}

/** The share of the jobs that ended by themselves and went well. */
export function successText(kind: { completed: number; failed: number }): string {
  const ended = kind.completed + kind.failed;
  // Rounded down, so one failure among thousands never reads as 100%.
  return ended ? `${Math.floor((kind.completed / ended) * 100)}%` : "—";
}

/** Success, usual time and what waits, for each kind of job (V0.12.143). */
function JobKinds({ background }: { background: SystemOverview["background"] }) {
  if (!background.job_kinds.length) return null;
  const waiting: Record<string, { files: number; seconds: number | null; what: string }> = {
    indexing: { files: background.indexing_queued, seconds: background.indexing_oldest_queue_seconds, what: "files" },
    embedding: { files: background.embedding_workspaces_waiting, seconds: background.embedding_oldest_queue_seconds, what: "workspaces" },
  };
  const waits = (kind: string, running: number) => {
    const entry = waiting[kind] ?? { files: running, seconds: null, what: "running or waiting" };
    if (!entry.files) return "nothing";
    return `${count(entry.files)} ${entry.what}${entry.seconds ? `, the oldest for ${medianText(entry.seconds)}` : ""}`;
  };
  return <section className="shared-settings-group">
    <PanelHeading description="last 7 days" icon={Activity} title="How jobs go" />
    <Table>
      <thead><tr><th scope="col">Kind</th><th scope="col">Went well</th><th scope="col">Completed</th><th scope="col">Failed</th><th scope="col">Usual time</th><th scope="col">Waiting now</th></tr></thead>
      <tbody>{background.job_kinds.map((kind) => <tr key={kind.kind}>
        <th scope="row">{kind.kind.replace(/_/g, " ")}</th>
        <td>{successText(kind)}</td><td>{count(kind.completed)}</td><td>{count(kind.failed)}</td><td>{medianText(kind.median_seconds)}</td><td>{waits(kind.kind, kind.running)}</td>
      </tr>)}</tbody>
    </Table>
  </section>;
}

export function JobsSection({ accessToken, canChange }: { accessToken: string; canChange: boolean }) {
  const [status, setStatus] = useAddressState("status", "all");
  const [page, setPage] = useState(0);
  const [cursors, setCursors] = useState<(string | null)[]>([null]);
  const cursor = cursors[page] ?? null;
  // Job changes in every workspace arrive on the System event stream; the
  // list then refreshes only now and then, as a safety net.
  const liveHub = useLiveEventHub("/v1/system/events", accessToken);
  const [result, isLoading, reload, , loadError] = useSystemData<{ items: SystemJob[]; total: number; nextCursor: string | null }>([...systemKeys.jobs(status), cursor], () => listSystemJobsPage(accessToken, status === "all" ? undefined : status, cursor), { refreshMs: liveHub.connected ? 60_000 : 10_000, silentError: true });
  const jobs = result?.items;
  const isLive = useLiveEvents((event) => {
    if (event.type === "resync" || event.type === "job") void invalidateKeys([systemKeys.jobsAll()]);
  }, liveHub);
  function changePage(next: number) {
    if (next === page + 1 && result?.nextCursor) {
      setCursors((current) => [...current.slice(0, next), result.nextCursor]);
      setPage(next);
    } else if (next >= 0 && next < page) setPage(next);
  }
  // The maintenance status is part of the overview, which the Overview page shares through the cache.
  const [overview, setOverview] = useServerState<SystemOverview | null>({ key: systemKeys.overview(), fetch: () => getSystemOverview(accessToken), initial: null, staleTime: 0 });
  const setMaintenance = (next: MaintenanceStatus) => setOverview((current) => current ? { ...current, background: { ...current.background, maintenance: next } } : current);

  async function cancel(job: SystemJob) {
    try { await cancelSharedJob(accessToken, job.id); showToast("success", "Cancellation requested; the job stops at its next step."); await reload(); }
    catch (error) { showToast("error", apiMessage(error, "The job could not be cancelled.")); }
  }

  async function retry(job: SystemJob) {
    try { await retrySystemJob(accessToken, job.id); showToast("success", "The job is running again."); await reload(); }
    catch (error) { showToast("error", apiMessage(error, "The job could not be run again.")); }
  }

  /** What happened, which try it was, and when the next one is. */
  function detail(job: SystemJob): string {
    const tried = (job.attempts ?? 1) > 1 ? ` (try ${job.attempts})` : "";
    const next = job.next_attempt_at && Date.parse(job.next_attempt_at) > Date.now() ? ` · tried again ${formatTime(job.next_attempt_at)}` : "";
    return `${job.error_message ?? job.stage.replace(/_/g, " ")}${tried}${next}`;
  }

  return <>
    {overview ? <ScheduledPanel works={overview.background.scheduled} /> : null}
    <MaintenancePanel accessToken={accessToken} onChanged={setMaintenance} status={overview?.background.maintenance ?? null} />
    <BackupsPanel accessToken={accessToken} canChange={canChange} />
    {overview ? <JobKinds background={overview.background} /> : null}
    <section className="shared-settings-group">
      <PanelHeading description={isLive ? "newest first · live" : "newest first · refreshes every 10 seconds"} icon={Activity} title="Jobs" />
      <Toolbar end={<RefreshButton isLoading={isLoading} onClick={() => void reload()} />} label="Job filters">
        <Field label="Status">{(control) => <Dropdown id={control.id} onValueChange={(value) => { setStatus(value); setPage(0); setCursors([null]); }} options={[{ label: "All", value: "all" }, { label: "Running", value: "running" }, { label: "Failed", value: "failed" }, { label: "Completed", value: "completed" }, { label: "Cancelled", value: "cancelled" }]} value={status} />}</Field>
      </Toolbar>
      {/* A failed refresh is a toast (useSystemData); a list that never loaded says so in place (V0.11.374). */}
      {loadError && !result ? <EmptyState action={<Button onClick={() => void reload()} type="button" variant="secondary">Try again</Button>} description={apiMessage(loadError)} title="Jobs could not be refreshed" /> : null}
      {jobs?.length ? <>
      <Table className="rm-dense-table rm-jobs-table">
        <thead><tr><th scope="col">Kind</th><th scope="col">Workspace</th><th scope="col">Status</th><th scope="col">Progress</th><th scope="col">Started</th><th scope="col">Updated</th><th scope="col">Detail</th><th scope="col"><span className="sr-only">Actions</span></th></tr></thead>
        <tbody>{jobs.map((job) => <tr key={job.id}>
          <th scope="row">{(job.kind ?? "indexing").replace(/_/g, " ")}</th>
          <td>{job.workspace_name ?? "—"}</td>
          <td>{job.status}{job.cancel_requested && job.status === "running" ? " (stopping)" : ""}</td>
          <td>{job.progress_total ? `${count(job.progress_current)} / ${count(job.progress_total)}` : count(job.progress_current)}</td>
          <td>{formatTime(job.created_at)}</td><td>{formatTime(job.updated_at)}</td>
          <td>{detail(job)}{job.advice ? <p className="shared-muted-copy">{job.advice}</p> : null}</td>
          <td>{job.status === "running" && !job.cancel_requested ? <Button onClick={() => void cancel(job)} variant="secondary">Stop</Button> : canChange && job.retryable ? <Button onClick={() => void retry(job)} variant="secondary">Retry</Button> : null}</td>
        </tr>)}</tbody>
      </Table>
      <Pagination onPageChange={changePage} page={page} pageSize={24} total={result?.total ?? jobs.length} />
      </> : jobs ? <EmptyState action={status === "all" ? <Button onClick={() => void reload()} variant="secondary">Refresh jobs</Button> : <Button onClick={() => { setStatus("all"); setPage(0); setCursors([null]); }} variant="secondary">Show all jobs</Button>} description={status === "all" ? "New jobs appear here when workspace work is queued." : "Try another status or show all jobs to see the queue."} title={status === "all" ? "No jobs yet" : "No jobs match"} /> : isLoading ? <SkeletonTable label="Loading jobs" /> : loadError ? null : <EmptyState action={<Button onClick={() => void reload()} variant="secondary">Try again</Button>} description="The job list is not available yet." title="Jobs unavailable" />}
    </section>
  </>;
}
