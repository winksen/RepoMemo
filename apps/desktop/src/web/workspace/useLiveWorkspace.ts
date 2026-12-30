import { useEffect, useMemo, useRef, useState } from "react";
import type { IndexingJobStatus, LiveEvent, WorkspaceActivityEvent } from "../../types";
import { getSharedRetrievalFacets, getSharedWorkspaceMetrics, getSharedWorkspaceOverview, listSharedArtifactWindow, listSharedIndexFailures } from "../../lib/sharedApi";
import { useLiveEventHub, useLiveEvents, type LiveEventHub } from "../../lib/liveEvents";
import { invalidateKeys, queryClient, workspaceInvalidation, workspaceKeys } from "../../lib/queryClient";
import { INDEX_POLL_ATTEMPTS, INDEX_POLL_INTERVAL_MS, LEDGER_ACTIONS, LIVE_FALLBACK_POLL_MS, LIVE_METRICS_DELAY_MS, LIVE_REFRESH_DELAY_MS, type LiveRefresh, MEMORY_ACTIONS, NO_LIVE_REFRESH, TASK_ACTIONS } from "../constants";
import { useArtifacts, useIndexFailures, useMetrics, useOverview, useRetrievalFacets, useRunningJobs } from "./data";

export type LiveWorkspace = {
  hub: LiveEventHub;
  /** The live event stream is open (polling is only a safety net). */
  isLive: boolean;
  /** Running jobs by id, as the stream reports them. */
  jobs: Record<string, IndexingJobStatus>;
  /** Shows a job as stopping until the stream says it ended. */
  markStopping: (jobId: string) => void;
  /** Indexing has been waiting longer than the page keeps polling. */
  indexingStalled: boolean;
};

/**
 * Keeps an open workspace page current. The workspace event stream reports job progress and every change other people
 * make, so only what an event touched is read again; `reload` reads everything, after a gap in the stream.
 */
export function useLiveWorkspace({ accessToken, workspaceId, showsEmbeddings, showsActivity, reload }: {
  accessToken: string;
  workspaceId: string;
  /** The open section shows how many passages are embedded, so each step of an embedding job counts. */
  showsEmbeddings: boolean;
  showsActivity: boolean;
  reload: () => Promise<void>;
}): LiveWorkspace {
  const [jobs, setJobs] = useState<Record<string, IndexingJobStatus>>({});
  const [, , runningJobsQuery] = useRunningJobs(accessToken, workspaceId);
  const waiting = useRef<LiveRefresh>({ ...NO_LIVE_REFRESH });
  const hub = useLiveEventHub(`/v1/workspaces/${encodeURIComponent(workspaceId)}/events`, accessToken);
  const isLive = useLiveEvents(onLiveEvent, hub);
  const indexingStalled = useIndexingPoll(accessToken, workspaceId, isLive);

  // Running jobs seed the live progress panel once per fetch.
  useEffect(() => {
    if (runningJobsQuery.data) setJobs(Object.fromEntries(runningJobsQuery.data.map((job) => [job.id, job])));
  }, [runningJobsQuery.dataUpdatedAt]);
  useEffect(() => () => {
    if (waiting.current.timer !== null) window.clearTimeout(waiting.current.timer);
    waiting.current = { ...NO_LIVE_REFRESH };
  }, [workspaceId]);

  function queueRefresh(parts: Partial<Omit<LiveRefresh, "timer">>) {
    const pending = Object.assign(waiting.current, parts);
    if (pending.timer !== null) return;
    // Metrics are costly to compute, so progress-only updates wait longer.
    const delay = pending.full || pending.ledger || pending.memory || pending.tasks ? LIVE_REFRESH_DELAY_MS : LIVE_METRICS_DELAY_MS;
    pending.timer = window.setTimeout(() => void refresh(), delay);
  }

  async function refresh() {
    const pending = waiting.current;
    waiting.current = { ...NO_LIVE_REFRESH };
    if (pending.full) { await reload(); return; }
    const stale: Array<readonly unknown[]> = [
      ...(pending.ledger ? workspaceInvalidation.ledger(workspaceId) : []),
      ...(pending.memory ? workspaceInvalidation.memory(workspaceId) : []),
      ...(pending.tasks ? workspaceInvalidation.tasks(workspaceId) : []),
    ];
    // Lists update at once; the figures follow a little later, once per burst.
    if (stale.length) queueRefresh({ metrics: true });
    if (pending.metrics) stale.push(...workspaceInvalidation.metrics(workspaceId));
    try {
      await invalidateKeys(stale);
    } catch { /* the next event, a reconnect or the fallback poll catches up */ }
  }

  function onJob(job: IndexingJobStatus) {
    const running = job.status === "running" || job.status === "pending";
    setJobs((current) => {
      const next = { ...current };
      if (running) next[job.id] = job; else delete next[job.id];
      return next;
    });
    const kind = job.kind || "indexing";
    if (!running && kind === "indexing") queueRefresh({ ledger: true });
    // Embedding progress moves the "passages embedded" figures.
    else if (kind === "embedding" && (!running || showsEmbeddings)) queueRefresh({ metrics: true });
  }

  function onActivity(activity: WorkspaceActivityEvent) {
    if (LEDGER_ACTIONS.has(activity.action)) queueRefresh({ ledger: true });
    if (MEMORY_ACTIONS.has(activity.action)) queueRefresh({ memory: true });
    if (TASK_ACTIONS.has(activity.action)) queueRefresh({ tasks: true });
    // A change of the workspace's template (here or on another device) is picked up by the next page that reads it.
    if (activity.action === "workspace_template_changed") void queryClient.invalidateQueries({ queryKey: workspaceKeys.template(workspaceId) });
    if (showsActivity) {
      queryClient.setQueryData<WorkspaceActivityEvent[]>(workspaceKeys.activity(workspaceId), (current) => [activity, ...(current ?? []).filter((entry) => entry.id !== activity.id)].slice(0, 100));
    }
  }

  function onLiveEvent(event: LiveEvent) {
    if (event.type === "resync") queueRefresh({ full: true });
    else if (event.type === "job") onJob(event.job);
    else if (event.type === "activity") onActivity(event.event);
  }

  function markStopping(jobId: string) {
    setJobs((current) => current[jobId] ? { ...current, [jobId]: { ...current[jobId], cancel_requested: true } } : current);
  }

  return { hub, isLive, jobs, markStopping, indexingStalled };
}

/**
 * New evidence is indexed by the server in the background. While anything is still waiting, this refreshes the ledger until it is
 * done, then gives up quietly so an artifact that failed to index does not keep the page polling forever; it answers whether it gave
 * up. With the live stream open, events do the refreshing and this only runs now and then as a safety net.
 */
function useIndexingPoll(accessToken: string, workspaceId: string, isLive: boolean): boolean {
  const [stalled, setStalled] = useState(false);
  const [artifacts, setArtifacts] = useArtifacts(accessToken, workspaceId);
  const [failures, setFailures] = useIndexFailures(accessToken, workspaceId);
  const [, setOverview] = useOverview(accessToken, workspaceId);
  const [, setMetrics] = useMetrics(accessToken, workspaceId);
  const [, setFacets] = useRetrievalFacets(accessToken, workspaceId);
  const pendingKey = useMemo(() => artifacts.filter((artifact) => !artifact.indexed_at && !failures[artifact.id]).map((artifact) => artifact.id).join(","), [artifacts, failures]);

  useEffect(() => {
    setStalled(false);
    if (!pendingKey) return;
    const interval = isLive ? LIVE_FALLBACK_POLL_MS : INDEX_POLL_INTERVAL_MS;
    const maxAttempts = Math.ceil((INDEX_POLL_ATTEMPTS * INDEX_POLL_INTERVAL_MS) / interval);
    let attempts = 0;
    /** Reads the ledger again and answers whether every file of it is dealt with. */
    async function settled() {
      const [nextWindow, nextFailures] = await Promise.all([listSharedArtifactWindow(accessToken, workspaceId), listSharedIndexFailures(accessToken, workspaceId)]);
      const failed = Object.fromEntries(nextFailures.map((failure) => [failure.artifact_id, failure]));
      setArtifacts(nextWindow.items);
      setFailures(failed);
      return nextWindow.items.every((artifact) => artifact.indexed_at || failed[artifact.id]);
    }
    const timer = window.setInterval(async () => {
      attempts += 1;
      try {
        if (await settled()) {
          window.clearInterval(timer);
          const [overview, metrics, facets] = await Promise.all([getSharedWorkspaceOverview(accessToken, workspaceId), getSharedWorkspaceMetrics(accessToken, workspaceId), getSharedRetrievalFacets(accessToken, workspaceId)]);
          setOverview(overview); setMetrics(metrics); setFacets(facets);
          return;
        }
      } catch { /* keep the last known state and try again */ }
      if (attempts >= maxAttempts) {
        window.clearInterval(timer);
        setStalled(true);
      }
    }, interval);
    return () => window.clearInterval(timer);
  }, [accessToken, isLive, pendingKey, workspaceId]);

  return stalled;
}
