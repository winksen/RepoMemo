//! Background indexing for shared evidence.
//!
//! Notes and uploads are indexed automatically after they are stored, so no
//! one has to press an "index" button per file. The queue lives in the server
//! process, and what it holds is in the database too: a file without a current index is
//! picked up again by [`IndexQueue::resume_pending`], and one that was being indexed (again,
//! for a person, perhaps) by [`IndexQueue::resume_interrupted`]. A file that ends the server
//! every time is given up after as many tries as any other failure gets (V0.12.139).

use std::{
    collections::{hash_map::Entry, HashMap, VecDeque},
    sync::{Arc, Mutex},
    time::{Duration, Instant},
};

use repomemo_api::{PendingArtifactIndex, RepoMemoCore};
use repomemo_domain::{ArtifactSummary, IndexingJobStatus};
use tokio::sync::{Notify, Semaphore};

use crate::embedding::EmbeddingQueue;
use crate::work_gate::{Work, WorkGate};

/// An attempt that failed for a passing reason ([`is_passing`]) is retried after
/// each of these delays, then given up on so an unreachable provider is not
/// hammered forever. Any other failure would repeat, so it is not retried.
/// Giving up records the reason for the shared client; the next server start or a
/// provider change tries again.
#[cfg(not(test))]
const RETRY_DELAYS: [Duration; 3] = [
    Duration::from_secs(30),
    Duration::from_secs(120),
    Duration::from_secs(600),
];
#[cfg(test)]
const RETRY_DELAYS: [Duration; 3] = [Duration::from_millis(20); 3];

/// Why a file is not tried again by itself: indexing it ended the server each time.
const STOPS_THE_SERVER: &str =
    "The server stopped every time it indexed this file, so it is left alone until someone indexes it again.";

#[derive(Debug, Clone)]
struct IndexRequest {
    /// Zero for the first try; counts retries already used.
    attempt: usize,
    artifact_id: String,
    workspace_id: String,
    title: String,
    actor_user_id: Option<String>,
    /// First-time indexing is worth an activity entry; a background refresh of
    /// an already indexed artifact is not.
    record_activity: bool,
    /// Someone added the file or asked for it, so it goes before what the server does by itself (V0.12.140).
    waited_for: bool,
    queued_at: Instant,
    /// The request that added it, so its log lines are found with the upload's (V0.12.204).
    asked_by: Option<String>,
}

/// After this many files somebody waits for, one of the others goes, so a busy day never holds them up for good.
const WAITED_FOR_IN_A_ROW: u32 = 4;

/// One workspace's waiting files: those somebody waits for, and the rest.
#[derive(Default)]
struct Lanes {
    waited_for: VecDeque<IndexRequest>,
    rest: VecDeque<IndexRequest>,
    in_a_row: u32,
}

impl Lanes {
    fn iter(&self) -> impl Iterator<Item = &IndexRequest> {
        self.waited_for.iter().chain(&self.rest)
    }

    fn is_empty(&self) -> bool {
        self.waited_for.is_empty() && self.rest.is_empty()
    }

    fn pop(&mut self) -> Option<IndexRequest> {
        if self.rest.is_empty() || (self.in_a_row < WAITED_FOR_IN_A_ROW && !self.waited_for.is_empty()) {
            self.in_a_row += 1;
            self.waited_for.pop_front()
        } else {
            self.in_a_row = 0;
            self.rest.pop_front()
        }
    }
}

#[derive(Default)]
struct FairIndexQueue {
    by_workspace: HashMap<String, Lanes>,
    turns: VecDeque<String>,
    retries_scheduled: u64,
}

impl FairIndexQueue {
    fn push(&mut self, request: IndexRequest) {
        let workspace = request.workspace_id.clone();
        let queue = self.by_workspace.entry(workspace.clone()).or_default();
        if queue.is_empty() {
            self.turns.push_back(workspace);
        }
        if request.attempt > 0 {
            self.retries_scheduled += 1;
        }
        if request.waited_for {
            queue.waited_for.push_back(request);
        } else {
            queue.rest.push_back(request);
        }
    }

    /// Somebody now waits for a file that is in the queue already.
    fn move_up(&mut self, workspace_id: &str, artifact_id: &str) {
        let Some(lanes) = self.by_workspace.get_mut(workspace_id) else {
            return;
        };
        let place = lanes.rest.iter().position(|request| request.artifact_id == artifact_id);
        if let Some(mut request) = place.and_then(|place| lanes.rest.remove(place)) {
            request.waited_for = true;
            lanes.waited_for.push_back(request);
        }
    }

    fn pop(&mut self) -> Option<IndexRequest> {
        let workspace = self.turns.pop_front()?;
        let queue = self.by_workspace.get_mut(&workspace)?;
        let request = queue.pop();
        if queue.is_empty() {
            self.by_workspace.remove(&workspace);
        } else {
            self.turns.push_back(workspace);
        }
        request
    }

    fn metrics(&self) -> (Option<u64>, usize, u64) {
        let oldest = self
            .by_workspace
            .values()
            .flat_map(|queue| queue.iter())
            .map(|request| request.queued_at.elapsed().as_secs())
            .max();
        let retrying = self
            .by_workspace
            .values()
            .flat_map(|queue| queue.iter())
            .filter(|request| request.attempt > 0)
            .count();
        (oldest, retrying, self.retries_scheduled)
    }
}

#[derive(Clone)]
struct IndexSender {
    state: Arc<Mutex<FairIndexQueue>>,
    wake: Arc<Notify>,
}

impl IndexSender {
    fn new() -> Self {
        Self {
            state: Arc::new(Mutex::new(FairIndexQueue::default())),
            wake: Arc::new(Notify::new()),
        }
    }
    fn send(&self, request: IndexRequest) -> Result<(), ()> {
        self.state.lock().map_err(|_| ())?.push(request);
        self.wake.notify_one();
        Ok(())
    }
    fn move_up(&self, workspace_id: &str, artifact_id: &str) {
        if let Ok(mut state) = self.state.lock() {
            state.move_up(workspace_id, artifact_id);
        }
    }
    async fn next(&self) -> IndexRequest {
        loop {
            let notified = self.wake.notified();
            if let Some(request) = self.state.lock().expect("index queue lock").pop() {
                repomemo_domain::timings::observe("queue", "indexing", request.queued_at.elapsed());
                return request;
            }
            notified.await;
        }
    }
    fn metrics(&self) -> (Option<u64>, usize, u64) {
        self.state.lock().map(|state| state.metrics()).unwrap_or((None, 0, 0))
    }
}

/// A person's re-index of one file: its job (made when it was asked for, so the
/// answer can carry it) and, until a worker picks the file up, the work itself.
/// The entry stays until the work is done, so asking again meanwhile gets the
/// same job instead of starting another.
struct ManualIndex {
    job: IndexingJobStatus,
    pending: Option<PendingArtifactIndex>,
    actor_user_id: String,
}

type ManualIndexes = Arc<tokio::sync::Mutex<HashMap<String, ManualIndex>>>;

/// The files waiting or being read, each with what a person asked of it since: the reading may have begun before the file
/// changed, so that request goes into the queue when the reading ends (V0.14.261).
type QueuedFiles = Mutex<HashMap<String, Option<IndexRequest>>>;

#[derive(Clone)]
pub struct IndexQueue {
    sender: IndexSender,
    queued: Arc<QueuedFiles>,
    manual: ManualIndexes,
    core: RepoMemoCore,
}

impl IndexQueue {
    /// Starts the queue worker on the current Tokio runtime. The worker stops
    /// once every clone of the queue has been dropped. Each indexed artifact
    /// asks `embeddings` to embed its workspace's new chunks.
    ///
    /// Indexing can call a vision provider, so `concurrency` caps how many
    /// artifacts are processed at once instead of one task per upload.
    pub(crate) fn start(core: RepoMemoCore, embeddings: EmbeddingQueue, concurrency: usize, gate: WorkGate) -> Self {
        let sender = IndexSender::new();
        let queued = Arc::new(QueuedFiles::default());
        let manual = ManualIndexes::default();
        tokio::spawn(run_worker(
            core.clone(),
            embeddings,
            queued.clone(),
            manual.clone(),
            sender.clone(),
            concurrency.max(1),
            gate,
        ));
        Self {
            sender,
            queued,
            manual,
            core,
        }
    }

    /// Schedules a newly stored artifact for indexing unless it is already
    /// indexed (a duplicate upload) or already waiting in the queue.
    pub fn enqueue(&self, artifact: &ArtifactSummary, actor_user_id: Option<&str>) {
        if artifact.indexed_at.is_some() {
            return;
        }
        queue_request(&self.queued, &self.sender, artifact, actor_user_id, 0, true);
    }

    /// The same for one of many files that came together, which nobody waits for one by one.
    pub fn enqueue_bulk(&self, artifact: &ArtifactSummary, actor_user_id: &str) {
        if artifact.indexed_at.is_none() {
            queue_request(&self.queued, &self.sender, artifact, Some(actor_user_id), 0, false);
        }
    }

    /// Goes on with the files the last process was indexing when it ended. Call before [`Self::resume_pending`], which would
    /// queue them as if they had never been tried.
    pub async fn resume_interrupted(&self, interrupted: Vec<repomemo_storage::InterruptedIndexJob>) {
        let storage = self.core.storage();
        for job in interrupted {
            let result = if job.starts > RETRY_DELAYS.len() as i64 {
                tracing::error!(artifact_id = %job.artifact_id, starts = job.starts, "Indexing this file ends the server; it is given up");
                storage
                    .record_index_failure(&job.artifact_id, STOPS_THE_SERVER, job.starts)
                    .await
            } else {
                storage.get_artifact_summary(&job.artifact_id).await.map(|artifact| {
                    let attempt = usize::try_from(job.starts).unwrap_or(0);
                    queue_request(
                        &self.queued,
                        &self.sender,
                        &artifact,
                        job.started_by.as_deref(),
                        attempt,
                        job.started_by.is_some(),
                    )
                })
            };
            if let Err(error) = result {
                tracing::error!(error = %error, artifact_id = %job.artifact_id, "Failed to go on with an interrupted file");
            }
        }
    }

    /// A person's request to index one file again. The file goes through this
    /// queue, behind the same cap as every other, and the answer is the job that
    /// will carry its progress. Asking again while that job is waiting or running
    /// gives the same job, so ten requests make one.
    pub async fn enqueue_manual(&self, artifact_id: &str, actor_user_id: &str) -> anyhow::Result<IndexingJobStatus> {
        // Held across the job's creation, so two requests at once make one job.
        let mut manual = self.manual.lock().await;
        if let Some(entry) = manual.get(artifact_id) {
            return Ok(entry.job.clone());
        }
        let pending = self.core.begin_index_artifact(artifact_id.to_owned()).await?;
        self.core
            .storage()
            .set_job_started_by(&pending.job.id, actor_user_id)
            .await?;
        let job = pending.job.clone();
        let summary = pending.summary().clone();
        manual.insert(
            artifact_id.to_owned(),
            ManualIndex {
                job: job.clone(),
                pending: Some(pending),
                actor_user_id: actor_user_id.to_owned(),
            },
        );
        drop(manual);
        // If the file is already waiting (or running) for an automatic pass, that
        // pass takes this work when its turn comes, or the worker queues it again.
        queue_request(&self.queued, &self.sender, &summary, Some(actor_user_id), 0, true);
        Ok(job)
    }

    /// Artifacts waiting for indexing or for a retry.
    pub fn queued_count(&self) -> usize {
        self.queued.lock().map(|queued| queued.len()).unwrap_or(0)
    }

    pub fn queue_metrics(&self) -> (Option<u64>, usize, u64) {
        self.sender.metrics()
    }

    /// Queues every artifact that was stored but never indexed (for example
    /// because the server stopped before the queue drained) and every artifact
    /// indexed by an older indexer version, so improvements to chunking reach
    /// existing evidence without anyone re-indexing by hand.
    pub async fn resume_pending(&self) {
        let given_up = self.core.storage().files_given_up(STOPS_THE_SERVER).await;
        match self.core.artifacts_needing_index().await {
            Ok(mut pending) => {
                if let Ok(given_up) = given_up {
                    pending.retain(|artifact| !given_up.contains(&artifact.id));
                }
                if !pending.is_empty() {
                    tracing::info!(count = pending.len(), "Resuming pending evidence indexing");
                }
                for artifact in &pending {
                    queue_request(&self.queued, &self.sender, artifact, None, 0, false);
                }
            }
            Err(error) => {
                tracing::error!(error = %error, "Failed to list artifacts waiting for indexing");
            }
        }
    }
}

/// Puts a file in the queue. One that is there already keeps its place, and is read once more if a person asks while it is read.
fn queue_request(
    queued: &QueuedFiles,
    sender: &IndexSender,
    artifact: &ArtifactSummary,
    actor_user_id: Option<&str>,
    attempt: usize,
    waited_for: bool,
) {
    let request = IndexRequest {
        attempt,
        artifact_id: artifact.id.clone(),
        workspace_id: artifact.workspace_id.clone(),
        title: artifact.title.clone(),
        actor_user_id: actor_user_id.map(str::to_owned),
        record_activity: artifact.indexed_at.is_none(),
        waited_for,
        queued_at: Instant::now(),
        asked_by: crate::request_id::current(),
    };
    let Ok(mut queued) = queued.lock() else {
        return;
    };
    match queued.entry(artifact.id.clone()) {
        Entry::Occupied(mut file) => {
            // What the server finds by itself is the file being read, which would never end.
            if actor_user_id.is_some() {
                file.insert(Some(request));
            }
            if waited_for {
                sender.move_up(&artifact.workspace_id, &artifact.id);
            }
        }
        Entry::Vacant(file) => {
            if sender.send(request).is_err() {
                tracing::error!(artifact_id = %artifact.id, "Indexing queue is closed");
                return;
            }
            file.insert(None);
        }
    }
}

/// A reading begins: it sees the file as it is now, so what was asked before is answered by it.
fn start_reading(queued: &QueuedFiles, artifact_id: &str) {
    if let Some(asked_since) = queued
        .lock()
        .ok()
        .as_mut()
        .and_then(|queued| queued.get_mut(artifact_id))
    {
        *asked_since = None;
    }
}

/// A reading ends: the file leaves the queue, or is read again for who asked meanwhile.
fn end_reading(queued: &QueuedFiles, sender: &IndexSender, artifact_id: &str) {
    let Ok(mut queued) = queued.lock() else {
        return;
    };
    let asked_since = queued.get_mut(artifact_id).and_then(Option::take);
    if !asked_since.is_some_and(|request| sender.send(request).is_ok()) {
        queued.remove(artifact_id);
    }
}

async fn run_worker(
    core: RepoMemoCore,
    embeddings: EmbeddingQueue,
    queued: Arc<QueuedFiles>,
    manual: ManualIndexes,
    sender: IndexSender,
    concurrency: usize,
    gate: WorkGate,
) {
    let permits = Arc::new(Semaphore::new(concurrency));
    loop {
        let Ok(permit) = permits.clone().acquire_owned().await else {
            break;
        };
        let request = sender.next().await;
        let working = gate.enter(Work::Indexing).await;
        let core = core.clone();
        let embeddings = embeddings.clone();
        let queued = queued.clone();
        let manual = manual.clone();
        let sender = sender.clone();
        tokio::spawn(async move {
            start_reading(&queued, &request.artifact_id);
            let indexed = index_one(&core, &embeddings, &request, &sender, &manual);
            let mut about = format!(
                "workspace_id={} artifact_id={}",
                request.workspace_id, request.artifact_id
            );
            if let Some(id) = &request.asked_by {
                about.push_str(&format!(" request_id={id}"));
            }
            let indexed =
                crate::request_id::work(about, crate::traces::record("job indexing", indexed, |retry| *retry));
            let retry_pending = indexed.await;
            // A request waiting for its retry stays "queued" so duplicates are
            // not added; the permit is released so other files keep moving.
            if !retry_pending {
                end_reading(&queued, &sender, &request.artifact_id);
                // A person's request that arrived after this file was picked up
                // has not been taken by anyone: queue the file again for it.
                let waiting = {
                    let mut manual = manual.lock().await;
                    match manual.get(&request.artifact_id) {
                        Some(entry) => match entry.pending.as_ref() {
                            Some(pending) => Some((pending.summary().clone(), entry.actor_user_id.clone())),
                            None => {
                                manual.remove(&request.artifact_id);
                                None
                            }
                        },
                        None => None,
                    }
                };
                if let Some((summary, actor)) = waiting {
                    queue_request(&queued, &sender, &summary, Some(&actor), 0, true);
                }
            }
            drop((working, permit));
        });
    }
}

/// Returns true when a retry was scheduled.
async fn index_one(
    core: &RepoMemoCore,
    embeddings: &EmbeddingQueue,
    request: &IndexRequest,
    sender: &IndexSender,
    manual: &ManualIndexes,
) -> bool {
    // A person asked for this file and has its job already: do that work, with
    // no retry (they ask again if it fails) and an activity entry in their name.
    let claimed = manual.lock().await.get_mut(&request.artifact_id).and_then(|entry| {
        entry
            .pending
            .take()
            .map(|pending| (pending, entry.actor_user_id.clone()))
    });
    if let Some((pending, actor)) = claimed {
        let about = format!("job_id={}", pending.job.id);
        match crate::request_id::work(about, core.finish_index_artifact(pending)).await {
            Ok(_) => {
                embeddings.request(&request.workspace_id);
                if let Err(error) = core
                    .storage()
                    .record_workspace_activity(
                        &request.workspace_id,
                        Some(&actor),
                        "artifact_indexed",
                        "artifact",
                        Some(&request.artifact_id),
                        &format!("Indexed evidence: {}.", request.title),
                    )
                    .await
                {
                    tracing::error!(error = %error, "Failed to record indexing activity");
                }
            }
            // The job already carries the reason; the log is for the operator.
            Err(error) => tracing::warn!(error = %error, artifact_id = %request.artifact_id, "Manual indexing failed"),
        }
        manual.lock().await.remove(&request.artifact_id);
        return false;
    }
    let attempts = (request.attempt + 1) as i64;
    let mut job_id = None;
    let result = match core.begin_index_artifact(request.artifact_id.clone()).await {
        Ok(pending) => {
            let id = pending.job.id.clone();
            if attempts > 1 {
                if let Err(error) = core.storage().set_job_retry(&id, attempts, None).await {
                    tracing::error!(error = %error, "Failed to record which try an indexing job is");
                }
            }
            let about = format!("job_id={id}");
            job_id = Some(id);
            crate::request_id::work(about, core.finish_index_artifact(pending)).await
        }
        Err(error) => Err(error),
    };
    if result.is_ok() {
        embeddings.request(&request.workspace_id);
    }
    match result {
        Ok(_) if !request.record_activity => false,
        Ok(_) => {
            if let Err(error) = core
                .storage()
                .record_workspace_activity(
                    &request.workspace_id,
                    request.actor_user_id.as_deref(),
                    "artifact_indexed",
                    "artifact",
                    Some(&request.artifact_id),
                    &format!("Indexed evidence: {}.", request.title),
                )
                .await
            {
                tracing::error!(error = %error, "Failed to record indexing activity");
            }
            false
        }
        Err(error) => {
            let reason = format!("{error:#}");
            let passing = is_passing(&error);
            if let Some(delay) = RETRY_DELAYS.get(request.attempt).copied().filter(|_| passing) {
                if let Some(job_id) = &job_id {
                    let next = chrono::Utc::now() + chrono::Duration::from_std(delay).unwrap_or_default();
                    if let Err(store_error) = core
                        .storage()
                        .set_job_retry(job_id, attempts, Some(&next.to_rfc3339()))
                        .await
                    {
                        tracing::error!(error = %store_error, "Failed to record when indexing is retried");
                    }
                }
                tracing::warn!(
                    error = %reason,
                    artifact_id = %request.artifact_id,
                    retry_in_secs = delay.as_secs_f32(),
                    "Automatic indexing failed; will retry"
                );
                let next = IndexRequest {
                    attempt: request.attempt + 1,
                    queued_at: Instant::now(),
                    asked_by: None,
                    ..request.clone()
                };
                let sender = sender.clone();
                tokio::spawn(async move {
                    tokio::time::sleep(delay).await;
                    let _ = sender.send(next);
                });
                return true;
            }
            tracing::warn!(
                error = %reason,
                artifact_id = %request.artifact_id,
                attempts = request.attempt + 1,
                passing,
                "Automatic indexing failed; giving up until the next restart or provider change"
            );
            if let Err(store_error) = core
                .storage()
                .record_index_failure(&request.artifact_id, &reason, (request.attempt + 1) as i64)
                .await
            {
                tracing::error!(error = %store_error, "Failed to record indexing failure");
            }
            false
        }
    }
}

/// Whether a failure is likely to pass on its own: the network, a timeout, a provider that is busy or broken for a
/// moment, a full disk or a busy database. Anything else (a file that cannot be read, a wrong key, a model that does not
/// exist) would fail the same way again.
fn is_passing(error: &anyhow::Error) -> bool {
    use std::io::ErrorKind;
    error.chain().any(|cause| {
        if let Some(provider) = cause.downcast_ref::<repomemo_ai::ProviderHttpError>() {
            return matches!(provider.status, 408 | 429 | 500..=599);
        }
        if let Some(request) = cause.downcast_ref::<reqwest::Error>() {
            return request.is_timeout() || request.is_connect() || request.is_request() || request.is_body();
        }
        if let Some(io) = cause.downcast_ref::<std::io::Error>() {
            return matches!(
                io.kind(),
                ErrorKind::TimedOut
                    | ErrorKind::ConnectionRefused
                    | ErrorKind::ConnectionReset
                    | ErrorKind::ConnectionAborted
                    | ErrorKind::NotConnected
                    | ErrorKind::BrokenPipe
                    | ErrorKind::StorageFull
            );
        }
        // What the database says reaches here as text.
        let text = cause.to_string();
        text.contains("database or disk is full")
            || text.contains("database is locked")
            || text.contains("pool timed out")
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_a_failure_that_can_pass_is_retried() {
        let provider = |status| anyhow::Error::new(repomemo_ai::ProviderHttpError::new(status, "refused".to_owned()));
        for status in [408, 429, 500, 502, 503] {
            assert!(is_passing(&provider(status)), "{status}");
            assert!(
                is_passing(&provider(status).context("while indexing")),
                "{status} with context"
            );
        }
        for status in [400, 401, 402, 403, 404] {
            assert!(!is_passing(&provider(status)), "{status}");
        }
        let timeout = std::io::Error::from(std::io::ErrorKind::TimedOut);
        assert!(is_passing(&anyhow::Error::new(timeout)));
        let full = std::io::Error::from(std::io::ErrorKind::StorageFull);
        assert!(is_passing(&anyhow::Error::new(full)));
        assert!(is_passing(&anyhow::anyhow!("database or disk is full")));
        assert!(!is_passing(&anyhow::anyhow!("This file could not be read.")));
    }

    #[test]
    fn a_busy_workspace_takes_turns_with_another_workspace() {
        let mut queue = FairIndexQueue::default();
        for (workspace_id, artifact_id) in [("a", "a1"), ("a", "a2"), ("a", "a3"), ("b", "b1")] {
            queue.push(IndexRequest {
                attempt: 0,
                artifact_id: artifact_id.to_owned(),
                workspace_id: workspace_id.to_owned(),
                title: artifact_id.to_owned(),
                actor_user_id: None,
                record_activity: false,
                waited_for: false,
                queued_at: Instant::now(),
                asked_by: None,
            });
        }
        let order = (0..4).map(|_| queue.pop().unwrap().artifact_id).collect::<Vec<_>>();
        assert_eq!(order, ["a1", "b1", "a2", "a3"]);
        queue.push(IndexRequest {
            attempt: 1,
            artifact_id: "retry".to_owned(),
            workspace_id: "b".to_owned(),
            title: "Retry".to_owned(),
            actor_user_id: None,
            record_activity: false,
            waited_for: false,
            queued_at: Instant::now(),
            asked_by: None,
        });
        assert_eq!(queue.metrics().1, 1);
        assert_eq!(queue.metrics().2, 1);
    }

    #[test]
    fn a_file_someone_waits_for_goes_first_and_the_rest_still_moves() {
        let request = |artifact_id: String, waited_for| IndexRequest {
            attempt: 0,
            title: artifact_id.clone(),
            artifact_id,
            workspace_id: "a".to_owned(),
            actor_user_id: None,
            record_activity: false,
            waited_for,
            queued_at: Instant::now(),
            asked_by: None,
        };
        let mut queue = FairIndexQueue::default();
        for index in 0..3 {
            queue.push(request(format!("old{index}"), false));
        }
        for index in 0..5 {
            queue.push(request(format!("new{index}"), true));
        }
        // Someone asks for one that was waiting behind.
        queue.move_up("a", "old2");
        let order: Vec<String> = std::iter::from_fn(|| queue.pop())
            .map(|request| request.artifact_id)
            .collect();
        assert_eq!(order, ["new0", "new1", "new2", "new3", "old0", "new4", "old2", "old1"]);
    }

    /// V0.11.247: one workspace's backlog does not hold up another's single file. With a hundred files waiting for A and
    /// one for B, B's starts within the first `concurrency + 1` starts, whatever the concurrency.
    #[test]
    fn a_hundred_waiting_files_do_not_hold_up_another_workspace() {
        let request = |workspace_id: &str, artifact_id: String| IndexRequest {
            attempt: 0,
            title: artifact_id.clone(),
            artifact_id,
            workspace_id: workspace_id.to_owned(),
            actor_user_id: None,
            record_activity: false,
            waited_for: false,
            queued_at: Instant::now(),
            asked_by: None,
        };
        for concurrency in [1, 2, 8] {
            let mut queue = FairIndexQueue::default();
            for index in 0..100 {
                queue.push(request("a", format!("a{index}")));
            }
            queue.push(request("b", "b1".to_owned()));
            let first: Vec<String> = (0..concurrency + 1)
                .filter_map(|_| queue.pop())
                .map(|request| request.artifact_id)
                .collect();
            assert!(
                first.iter().any(|id| id == "b1"),
                "concurrency {concurrency}: {first:?}"
            );
        }
    }

    /// V0.14.261: a new version that arrives while the old one is read is read too.
    #[test]
    fn a_file_that_changes_while_it_is_read_is_read_again() {
        let file: ArtifactSummary = serde_json::from_value(serde_json::json!({
            "id": "file", "workspace_id": "a", "source_id": "s", "source_name": "Uploads", "artifact_type": "file",
            "title": "File", "path": "file.md", "content_hash": "h", "size_bytes": 1, "created_at": "", "updated_at": "",
        }))
        .unwrap();
        let (queued, sender) = (QueuedFiles::default(), IndexSender::new());
        let ask = |actor| queue_request(&queued, &sender, &file, actor, 0, true);
        let next = || sender.state.lock().unwrap().pop();

        ask(Some("person"));
        ask(Some("person"));
        assert!(next().is_some());
        assert!(next().is_none(), "asked twice while it waits: read once");
        start_reading(&queued, "file");
        ask(None);
        end_reading(&queued, &sender, "file");
        assert!(next().is_none(), "the server asked for what was being read");

        ask(Some("person"));
        assert!(next().is_some());
        start_reading(&queued, "file");
        ask(Some("person"));
        assert!(next().is_none(), "never read twice at once");
        end_reading(&queued, &sender, "file");
        assert!(next().is_some(), "read again");
        start_reading(&queued, "file");
        end_reading(&queued, &sender, "file");
        assert!(next().is_none());
        assert!(queued.lock().unwrap().is_empty());
    }

    #[tokio::test]
    async fn a_file_that_ends_the_server_each_time_is_given_up() {
        let data_dir = std::env::temp_dir().join(format!("repomemo-index-stops-{}", uuid::Uuid::new_v4()));
        let core = RepoMemoCore::boot(data_dir.clone()).await.unwrap();
        let workspace = core.create_workspace("Queue".to_owned()).await.unwrap();
        let mut files = Vec::new();
        for title in ["Once", "Always"] {
            let text = format!("{title}: one passage.");
            files.push(
                core.import_text(workspace.id.clone(), title.to_owned(), text, None)
                    .await
                    .unwrap()
                    .id,
            );
        }
        let queue = IndexQueue {
            sender: IndexSender::new(),
            queued: Arc::default(),
            manual: ManualIndexes::default(),
            core: core.clone(),
        };
        let job = |artifact_id: &String, starts| repomemo_storage::InterruptedIndexJob {
            artifact_id: artifact_id.clone(),
            started_by: None,
            starts,
        };
        queue
            .resume_interrupted(vec![job(&files[0], 1), job(&files[1], 4)])
            .await;
        queue.resume_pending().await;
        let next = queue.sender.next().await;
        assert_eq!((next.artifact_id.as_str(), next.attempt), (files[0].as_str(), 1));
        assert!(
            queue.sender.state.lock().unwrap().pop().is_none(),
            "the other is left alone"
        );
        drop(queue);
        drop(core);
        let _ = std::fs::remove_dir_all(data_dir);
    }

    /// V0.2.151: a person's re-index of one file is one job however often it is
    /// asked for while the file waits, and the job remembers who started it.
    #[tokio::test]
    async fn ten_requests_for_one_file_make_one_job() {
        let data_dir = std::env::temp_dir().join(format!("repomemo-index-queue-{}", uuid::Uuid::new_v4()));
        let core = RepoMemoCore::boot(data_dir.clone()).await.unwrap();
        let workspace = core.create_workspace("Queue".to_owned()).await.unwrap();
        let artifact = core
            .import_text(
                workspace.id.clone(),
                "Queued".to_owned(),
                "One passage.".to_owned(),
                Some("Markdown".to_owned()),
            )
            .await
            .unwrap();
        let other = core
            .import_text(
                workspace.id.clone(),
                "Other".to_owned(),
                "Another passage.".to_owned(),
                Some("Markdown".to_owned()),
            )
            .await
            .unwrap();

        let mut people = Vec::new();
        for email in ["first@example.com", "second@example.com"] {
            people.push(core.storage().create_user(email, "Person", "hash").await.unwrap().id);
        }

        // A queue whose worker has not started: the requests stay where they were put.
        let sender = IndexSender::new();
        let queue = IndexQueue {
            sender,
            queued: Arc::default(),
            manual: ManualIndexes::default(),
            core: core.clone(),
        };
        let first = queue.enqueue_manual(&artifact.id, &people[0]).await.unwrap();
        for _ in 0..9 {
            let again = queue.enqueue_manual(&artifact.id, &people[1]).await.unwrap();
            assert_eq!(again.id, first.id, "the same job comes back while the file waits");
        }
        assert_eq!(queue.sender.next().await.artifact_id, artifact.id);
        assert!(
            queue.sender.state.lock().unwrap().pop().is_none(),
            "the file is in the queue once"
        );
        let jobs = core
            .storage()
            .list_workspace_jobs(&workspace.id, Some("indexing"), None, 50)
            .await
            .unwrap();
        assert_eq!(jobs.len(), 1, "one job for ten requests");
        assert_eq!(
            core.storage().job_started_by(&first.id).await.unwrap().as_deref(),
            Some(people[0].as_str())
        );

        // Another file has a job of its own.
        let second = queue.enqueue_manual(&other.id, &people[1]).await.unwrap();
        assert_ne!(second.id, first.id);
        assert_eq!(
            core.storage().job_started_by(&second.id).await.unwrap().as_deref(),
            Some(people[1].as_str())
        );

        drop(queue);
        drop(core);
        let _ = std::fs::remove_dir_all(data_dir);
    }
}
