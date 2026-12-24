//! Import of a workspace archive into a new workspace (roadmap O2b).
//!
//! The archive (see `workspace_export.rs`) is received into a temporary file,
//! never into memory, and read back entry by entry. `dry_run=true` reads it
//! all the same, verifies every checksum and checks the records against each
//! other and against this server's limits, and writes nothing. A real import
//! stores the files, creates the workspace and writes its records in one
//! transaction; if that fails the workspace is removed again.
//!
//! With `background=true` (V0.3.20) the archive is still received by the request, but the checking and the
//! writing run as a job the request does not wait for: it answers `202` with a job id, and
//! `GET /v1/workspaces/import/jobs/{id}` reports the stage and the progress, then the report. The archive and a note of what was asked
//! stay in the data folder until the import ends, so a server that stops in between begins it again under the same id (V0.12.137):
//! the stored files are the same ones, and a workspace it had begun is removed first.
//!
//! With `workspace_id=` the archive goes into that workspace instead of a new one (V0.12.138): what is there already is left as it
//! is, the report counts what is new, the same and different, and only what is new is stored and written.
//!
//! An archive is only as trustworthy as whoever wrote it, so the importer
//! gets what it holds and nothing more: records are credited to the importer
//! (the archive's names are kept in the text), no account is matched by
//! address, and nothing in it can carry a secret, a server path or a role.

use std::collections::{HashMap, HashSet};
use std::io::BufReader;
use std::path::{Path as FsPath, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Instant;

use axum::{
    body::Body,
    extract::{Path, Query, State},
    http::{header, HeaderMap, StatusCode},
    response::{IntoResponse, Response},
    Json,
};
use repomemo_api::ArchiveReader;
use repomemo_domain::{
    ArchiveImportReport, ArchiveManifest, ArchiveMatches, ArchiveMergeKind, WorkspaceArchiveData, ARCHIVE_BLOB_PREFIX,
    ARCHIVE_DATA_ENTRY, ARCHIVE_MANIFEST_ENTRY,
};
use repomemo_storage::StorageEngine;
use serde::{Deserialize, Serialize};
use tokio::io::AsyncWriteExt;
use tokio_stream::StreamExt;

use crate::quotas::{format_bytes, free_disk_bytes};
use crate::{
    consume_heavy_quota, map_storage_error, record_workspace_activity, require_workspace_admin, ApiError, AppState,
    AuthenticatedSubject, ManagingSubject,
};

const MIB: u64 = 1024 * 1024;
/// The manifest is small; a larger one is not one.
const MANIFEST_MAX_BYTES: u64 = 8 * MIB;
/// The records of a workspace, as JSON.
const DATA_MAX_BYTES: u64 = 256 * MIB;
/// One stored file, as the server accepts it for upload at the most.
const BLOB_MAX_BYTES: u64 = 1024 * MIB;
/// Passages of at most this many files are found again during the import
/// (they have to be indexed to be found); the rest widen to their file.
const INLINE_INDEX_FILES: usize = 100;
/// An archive may unpack to this many times its own size at the most. Text compresses ten to
/// thirty times; a file that claims more is a compression bomb.
const MAX_EXPANSION: u64 = 100;
/// Whatever the ratio, an archive may always unpack to this much.
const EXPANSION_ALLOWANCE: u64 = 64 * MIB;
/// Temporary files older than this are leftovers of an interrupted import.
const STALE_AFTER: std::time::Duration = std::time::Duration::from_secs(24 * 60 * 60);
/// Imports running at once on the whole server; a person has one at a time.
const MAX_RUNNING_IMPORTS: usize = 2;
/// A finished job is kept this long for its owner to read.
const FINISHED_KEPT: std::time::Duration = std::time::Duration::from_secs(60 * 60);
/// Finished jobs kept for one person, and for the whole server: a report can be large, and a person who checks
/// archives one after the other must not fill the server's memory for an hour (V0.3.26).
const FINISHED_PER_OWNER: usize = 5;
const FINISHED_IN_ALL: usize = 100;

/// Where a background import is: kept in memory, read by its owner (V0.3.20).
#[derive(Debug, Clone, Serialize)]
pub(crate) struct ImportJobStatus {
    pub(crate) id: String,
    /// `running`, `done` or `failed`.
    pub(crate) status: &'static str,
    /// `checking`, `storing_files`, `writing_records`, then `finished`.
    pub(crate) stage: &'static str,
    pub(crate) progress_current: u64,
    /// Bytes to store; 0 while not known or when the stage has no count.
    pub(crate) progress_total: u64,
    /// The report: of a dry run, or of the workspace made; also kept when a real import was refused with problems.
    pub(crate) report: Option<ArchiveImportReport>,
    pub(crate) error: Option<String>,
}

struct ImportJob {
    owner: String,
    finished: Option<Instant>,
    status: ImportJobStatus,
}

impl ImportJob {
    fn new(owner: &str, id: &str) -> Self {
        Self {
            owner: owner.to_owned(),
            finished: None,
            status: ImportJobStatus {
                id: id.to_owned(),
                status: "running",
                stage: "checking",
                progress_current: 0,
                progress_total: 0,
                report: None,
                error: None,
            },
        }
    }
}

/// How often an import is begun again: one that stops the server every time must not do so for ever.
const MAX_STARTS: u32 = 3;

/// What was asked of a background import, kept beside its archive until it ends.
#[derive(Debug, Serialize, Deserialize)]
struct KeptImport {
    id: String,
    user_id: String,
    query: ImportQuery,
    starts: u32,
    /// The workspace it made, which is not whole until the import ends.
    workspace_id: Option<String>,
}

impl KeptImport {
    fn path(archive: &FsPath) -> PathBuf {
        archive.with_extension("json")
    }

    fn save(&self, archive: &FsPath) -> std::io::Result<()> {
        // Written beside and renamed, so a stop never leaves half a note.
        let partial = archive.with_extension("json-part");
        std::fs::write(&partial, serde_json::to_vec(self)?)?;
        std::fs::rename(partial, Self::path(archive))
    }

    fn read(note: &FsPath) -> Option<Self> {
        serde_json::from_slice(&std::fs::read(note).ok()?).ok()
    }

    fn forget(archive: &FsPath) {
        let _ = std::fs::remove_file(Self::path(archive));
        let _ = std::fs::remove_file(archive);
    }
}

/// The background imports of the server.
#[derive(Clone, Default)]
pub(crate) struct ImportJobs(Arc<Mutex<HashMap<String, ImportJob>>>);

impl ImportJobs {
    fn lock(&self) -> std::sync::MutexGuard<'_, HashMap<String, ImportJob>> {
        self.0.lock().unwrap_or_else(|poisoned| poisoned.into_inner())
    }

    /// Starts a job for `owner`: refused while they have one running, or when the server has enough.
    pub(crate) fn start(&self, owner: &str) -> Result<String, ApiError> {
        let mut jobs = self.lock();
        jobs.retain(|_, job| job.finished.is_none_or(|at| at.elapsed() < FINISHED_KEPT));
        let running: Vec<&ImportJob> = jobs.values().filter(|job| job.finished.is_none()).collect();
        if running.iter().any(|job| job.owner == owner) {
            return Err(ApiError::conflict(
                "An import of yours is still running. Wait for it to finish, then import the next archive.",
            ));
        }
        if running.len() >= MAX_RUNNING_IMPORTS {
            return Err(ApiError::new(
                StatusCode::TOO_MANY_REQUESTS,
                "imports_busy",
                "The server is importing other archives right now. Try again in a few minutes.",
            ));
        }
        let id = crate::auth::random_secret();
        jobs.insert(id.clone(), ImportJob::new(owner, &id));
        Ok(id)
    }

    /// Takes up an import the last process did not end, under the id its owner knows.
    fn resume(&self, owner: &str, id: &str) {
        self.lock().insert(id.to_owned(), ImportJob::new(owner, id));
    }

    /// Gives a slot back without a result: an import that was answered directly, or whose request went away.
    fn release(&self, id: &str) {
        self.lock().remove(id);
    }

    fn update(&self, id: &str, change: impl FnOnce(&mut ImportJobStatus)) {
        if let Some(job) = self.lock().get_mut(id) {
            change(&mut job.status);
        }
    }

    fn finish(&self, id: &str, report: Option<ArchiveImportReport>, error: Option<String>) {
        let mut jobs = self.lock();
        let Some(job) = jobs.get_mut(id) else {
            return;
        };
        job.finished = Some(Instant::now());
        job.status.status = if error.is_some() { "failed" } else { "done" };
        job.status.stage = "finished";
        job.status.progress_current = job.status.progress_total;
        job.status.report = report;
        job.status.error = error;
        let owner = job.owner.clone();
        // The oldest finished jobs of this person beyond five go, and then the oldest of all beyond a hundred.
        let mut own: Vec<(Instant, String)> = jobs
            .iter()
            .filter(|(_, job)| job.owner == owner)
            .filter_map(|(key, job)| job.finished.map(|at| (at, key.clone())))
            .collect();
        own.sort();
        for (_, key) in own.iter().take(own.len().saturating_sub(FINISHED_PER_OWNER)) {
            jobs.remove(key);
        }
        let all = jobs.values().filter(|job| job.finished.is_some()).count();
        if all > FINISHED_IN_ALL {
            let mut rest: Vec<(Instant, String)> = jobs
                .iter()
                .filter_map(|(key, job)| job.finished.map(|at| (at, key.clone())))
                .collect();
            rest.sort();
            for (_, key) in rest.into_iter().take(all - FINISHED_IN_ALL) {
                jobs.remove(&key);
            }
        }
    }

    /// The job, for the person who started it and for a system administrator.
    pub(crate) fn status_for(&self, id: &str, user_id: &str, is_system_admin: bool) -> Option<ImportJobStatus> {
        self.lock()
            .get(id)
            .filter(|job| job.owner == user_id || is_system_admin)
            .map(|job| job.status.clone())
    }
}

/// A place among the server's running imports, given back when it is dropped (an import that waits for its answer, a
/// dry run, a request that is cancelled), unless the job goes on in the background.
struct ImportSlot {
    jobs: ImportJobs,
    id: String,
    held: bool,
}

impl ImportSlot {
    fn take(jobs: &ImportJobs, owner: &str) -> Result<Self, ApiError> {
        Ok(Self {
            jobs: jobs.clone(),
            id: jobs.start(owner)?,
            held: true,
        })
    }

    /// The job goes on by itself: it ends with its own `finish`.
    fn keep(mut self) -> String {
        self.held = false;
        self.id.clone()
    }
}

impl Drop for ImportSlot {
    fn drop(&mut self) {
        if self.held {
            self.jobs.release(&self.id);
        }
    }
}

/// Stops the blocking read of an archive when the request that wanted it goes away.
struct CancelOnDrop(Arc<AtomicBool>);

impl Drop for CancelOnDrop {
    fn drop(&mut self) {
        self.0.store(true, Ordering::Relaxed);
    }
}

type FileReader = ArchiveReader<BufReader<std::fs::File>>;

/// Reads the archive's entries on a blocking thread, one at a time, so decompressing never holds an async worker.
struct EntryReader(Option<FileReader>);

impl EntryReader {
    async fn next(&mut self, max_entry_bytes: u64) -> Result<Option<(String, Vec<u8>)>, ApiError> {
        let mut reader = self
            .0
            .take()
            .ok_or_else(|| ApiError::internal("the archive reader was lost"))?;
        let (reader, entry) = tokio::task::spawn_blocking(move || {
            let entry = reader.next_entry(max_entry_bytes);
            (reader, entry)
        })
        .await
        .map_err(ApiError::internal)?;
        self.0 = Some(reader);
        entry.map_err(damaged)
    }

    fn limit_unpacked(&mut self, more: u64) {
        if let Some(reader) = self.0.as_mut() {
            reader.limit_unpacked(more);
        }
    }
}

/// What a running import reports as it goes; does nothing for an import that waits for its answer.
struct Progress {
    jobs: ImportJobs,
    id: Option<String>,
    /// The archive of an import that is begun again when the server stops.
    kept: Option<PathBuf>,
}

impl Progress {
    fn none() -> Self {
        Self {
            jobs: ImportJobs::default(),
            id: None,
            kept: None,
        }
    }

    /// Notes the workspace the import made, so that beginning again removes it first.
    fn made(&self, workspace_id: &str) -> Result<(), ApiError> {
        let Some(archive) = &self.kept else {
            return Ok(());
        };
        let Some(mut note) = KeptImport::read(&KeptImport::path(archive)) else {
            return Ok(());
        };
        note.workspace_id = Some(workspace_id.to_owned());
        note.save(archive).map_err(ApiError::internal)
    }

    fn stage(&self, stage: &'static str, total: u64) {
        if let Some(id) = &self.id {
            self.jobs.update(id, |status| {
                status.stage = stage;
                status.progress_current = 0;
                status.progress_total = total;
            });
        }
    }

    fn advance(&self, current: u64) {
        if let Some(id) = &self.id {
            self.jobs.update(id, |status| {
                status.progress_current = current.min(status.progress_total.max(current))
            });
        }
    }
}

#[derive(Debug, Serialize, Deserialize)]
pub(crate) struct ImportQuery {
    /// The organization of the new workspace.
    #[serde(default)]
    organization_id: String,
    /// The workspace to bring the archive into, instead of a new one (V0.12.138).
    #[serde(default)]
    workspace_id: Option<String>,
    #[serde(default)]
    dry_run: bool,
    /// A name for the new workspace; the archive's own by default.
    name: Option<String>,
    /// Answer `202` with a job to follow once the archive is received, instead of waiting for the result (V0.3.20).
    #[serde(default)]
    background: bool,
}

/// Removes the temporary file however the import ends.
struct TempFile(PathBuf);

impl TempFile {
    /// The file stays; whoever keeps it removes it.
    fn keep(mut self) -> PathBuf {
        std::mem::take(&mut self.0)
    }
}

impl Drop for TempFile {
    fn drop(&mut self) {
        let _ = std::fs::remove_file(&self.0);
    }
}

/// `POST /v1/workspaces/import?organization_id=&dry_run=&name=`: the body is
/// the archive. 200 with a report for a dry run, 201 with the new workspace.
pub(crate) async fn import_workspace(
    ManagingSubject(subject): ManagingSubject,
    State(state): State<AppState>,
    Query(mut query): Query<ImportQuery>,
    headers: HeaderMap,
    body: Body,
) -> Result<Response, ApiError> {
    crate::verification::require_verified(&state, &subject.user_id).await?;
    if let Some(workspace_id) = &query.workspace_id {
        require_workspace_admin(&state, &subject, workspace_id).await?;
        // The templates and the timings of an import go by its organization, which the workspace says.
        let organization = state.storage.workspace_organization(workspace_id).await;
        query.organization_id = organization.map_err(map_storage_error)?.unwrap_or_default();
    } else {
        if !query.dry_run {
            crate::quotas::check_new_workspace(&state, &subject).await?;
        }
        state
            .storage
            .check_can_create_workspace(&subject.user_id, &query.organization_id)
            .await
            .map_err(map_storage_error)?;
    }
    consume_heavy_quota(&state, &subject)?;
    let started = std::time::Instant::now();

    // An archive that announces its size is refused before it is read when it is too large, or when the disk could
    // not take it and keep its floor of free space (V0.11.123).
    check_room_to_receive(&state, &headers)?;
    // Every import, a dry run and one that waits for its answer included, takes its place first, so a person's second
    // archive, or one more than the server takes at once, is refused before the body is read (V0.3.26) and not after
    // two gibibytes were sent. The place is given back when the import ends or its request goes away.
    let slot = ImportSlot::take(&state.import_jobs, &subject.user_id)?;
    let temporary = match receive(&state, body).await {
        Ok(temporary) => temporary,
        Err(error) => {
            if query.background {
                state
                    .import_jobs
                    .finish(&slot.keep(), None, Some(error.message.clone()));
            }
            return Err(error);
        }
    };
    if query.background {
        let id = slot.keep();
        let answer = serde_json::json!({ "job_id": id });
        let note = KeptImport {
            id,
            user_id: subject.user_id.clone(),
            query,
            starts: 1,
            workspace_id: None,
        };
        // From here on the archive goes when the import ends, not when this request does.
        let archive = temporary.keep();
        if let Err(error) = note.save(&archive) {
            KeptImport::forget(&archive);
            state
                .import_jobs
                .finish(&note.id, None, Some("The import could not be started.".to_owned()));
            return Err(ApiError::internal(error));
        }
        // The checking and the writing run on their own; this answers as soon as the archive is here.
        tokio::spawn(run_kept(state, subject, note, archive));
        return Ok((StatusCode::ACCEPTED, Json(answer)).into_response());
    }
    let report = read_archive(&state, &subject, &query, &temporary.0, &Progress::none()).await?;
    drop(temporary);
    drop(slot);

    if !report.problems.is_empty() && !query.dry_run {
        return Err(ApiError::bad_request(summarize(&report.problems)));
    }
    crate::record_timing(
        "workspace_import",
        &query.organization_id,
        started,
        report.counts.artifacts as usize,
    );
    let status = if report.dry_run {
        StatusCode::OK
    } else {
        StatusCode::CREATED
    };
    Ok((status, Json(report)).into_response())
}

/// Imports an archive that is already on this server, for the console (V0.12.200); the archive stays.
pub(crate) async fn import_file(
    state: &AppState,
    subject: &AuthenticatedSubject,
    path: &FsPath,
    organization_id: &str,
    name: Option<String>,
    dry_run: bool,
) -> Result<ArchiveImportReport, ApiError> {
    let query = ImportQuery {
        organization_id: organization_id.to_owned(),
        workspace_id: None,
        dry_run,
        name,
        background: false,
    };
    let _slot = ImportSlot::take(&state.import_jobs, &subject.user_id)?;
    read_archive(state, subject, &query, path, &Progress::none()).await
}

/// Runs a background import to its end and then removes its archive. A server that is closing leaves both for the next start.
async fn run_kept(state: AppState, subject: AuthenticatedSubject, note: KeptImport, archive: PathBuf) {
    let started = Instant::now();
    let KeptImport { id, query, .. } = note;
    let progress = Progress {
        jobs: state.import_jobs.clone(),
        id: Some(id.clone()),
        kept: Some(archive.clone()),
    };
    let outcome = read_archive(&state, &subject, &query, &archive, &progress).await;
    if outcome.is_err() && state.closing.load(Ordering::SeqCst) {
        return;
    }
    KeptImport::forget(&archive);
    match outcome {
        Ok(report) if report.problems.is_empty() || report.dry_run => {
            crate::record_timing(
                "workspace_import",
                &query.organization_id,
                started,
                report.counts.artifacts as usize,
            );
            state.import_jobs.finish(&id, Some(report), None)
        }
        Ok(report) => {
            let message = summarize(&report.problems);
            state.import_jobs.finish(&id, Some(report), Some(message))
        }
        Err(error) => state.import_jobs.finish(&id, None, Some(error.message)),
    }
}

/// Begins again the background imports the last process did not end.
pub(crate) async fn resume(state: &AppState) {
    let Ok(entries) = std::fs::read_dir(state.storage.data_dir().join("imports")) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.extension().is_none_or(|extension| extension != "json") {
            continue;
        }
        let archive = path.with_extension("tmp");
        let Some(mut note) = KeptImport::read(&path).filter(|_| archive.exists()) else {
            KeptImport::forget(&archive);
            continue;
        };
        state.import_jobs.resume(&note.user_id, &note.id);
        // What it had made is not whole; the archive makes it again.
        if let Some(workspace_id) = note.workspace_id.take() {
            match state.storage.delete_workspace(&workspace_id).await {
                Err(error)
                    if !matches!(
                        repomemo_domain::classify(&error),
                        Some((repomemo_domain::ErrorKind::NotFound, _))
                    ) =>
                {
                    tracing::error!(workspace_id, error = %format!("{error:#}"), "The workspace of an interrupted import could not be removed");
                    state.import_jobs.finish(
                        &note.id,
                        None,
                        Some("The import was interrupted and could not begin again.".to_owned()),
                    );
                    continue;
                }
                _ => {}
            }
        }
        note.starts += 1;
        let subject = AuthenticatedSubject {
            user_id: note.user_id.clone(),
            expires_at: u64::try_from(chrono::Utc::now().timestamp()).unwrap_or(0) + 600,
            session_version: 0,
            is_system_admin: false,
            is_app_admin: false,
            is_cairn_admin: false,
            token: None,
            writes: true,
        };
        let allowed = match &note.query.workspace_id {
            Some(workspace_id) => require_workspace_admin(state, &subject, workspace_id).await.map(|_| ()),
            None => state
                .storage
                .check_can_create_workspace(&note.user_id, &note.query.organization_id)
                .await
                .map_err(map_storage_error),
        };
        let refused = if note.starts > MAX_STARTS {
            Some("The server stopped during this import every time it began, so it was given up.".to_owned())
        } else if let Err(error) = allowed {
            Some(error.message)
        } else {
            note.save(&archive).err().map(|error| error.to_string())
        };
        if let Some(refused) = refused {
            KeptImport::forget(&archive);
            state.import_jobs.finish(&note.id, None, Some(refused));
            continue;
        }
        tracing::info!(import = %note.id, starts = note.starts, "Beginning an interrupted import again");
        tokio::spawn(run_kept(state.clone(), subject, note, archive));
    }
}

fn summarize(problems: &[String]) -> String {
    problems.iter().take(3).cloned().collect::<Vec<_>>().join(" ")
}

/// `GET /v1/workspaces/import/jobs/{id}`: where a background import is. Only the person who started it
/// (or a system administrator) can ask; anyone else is told there is no such job.
pub(crate) async fn import_job(
    ManagingSubject(subject): ManagingSubject,
    State(state): State<AppState>,
    Path(job_id): Path<String>,
) -> Result<Json<ImportJobStatus>, ApiError> {
    state
        .import_jobs
        .status_for(&job_id, &subject.user_id, subject.is_system_admin)
        .map(Json)
        .ok_or_else(|| ApiError::not_found("That import was not found. It may have finished long ago."))
}

/// Refuses, from the size the request announces, an archive that is too large or that the disk could not take.
fn check_room_to_receive(state: &AppState, headers: &HeaderMap) -> Result<(), ApiError> {
    let Some(announced) = headers
        .get(header::CONTENT_LENGTH)
        .and_then(|value| value.to_str().ok())
        .and_then(|value| value.parse::<u64>().ok())
    else {
        return Ok(());
    };
    let limit = state.max_import_bytes;
    if announced > limit {
        return Err(ApiError::new(
            StatusCode::PAYLOAD_TOO_LARGE,
            "archive_too_large",
            format!(
                "This archive is larger than the {} this server imports. An administrator can raise REPOMEMO_MAX_IMPORT_MB.",
                format_bytes(limit)
            ),
        ));
    }
    let floor = state.settings().disk_floor_mb * MIB;
    if floor > 0 && free_disk_bytes(state.storage.data_dir()).is_some_and(|free| free < floor.saturating_add(announced))
    {
        return Err(ApiError::new(
            StatusCode::INSUFFICIENT_STORAGE,
            "disk_full",
            "The server does not have the disk space to receive this archive.",
        ));
    }
    Ok(())
}

/// Streams the request body into a file in the data folder, refusing more
/// than the server accepts.
async fn receive(state: &AppState, body: Body) -> Result<TempFile, ApiError> {
    let directory = state.storage.data_dir().join("imports");
    tokio::fs::create_dir_all(&directory)
        .await
        .map_err(ApiError::internal)?;
    remove_stale(&directory).await;
    let limit = state.max_import_bytes;
    static COUNTER: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
    let sequence = COUNTER.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    let stamp = chrono::Utc::now().timestamp_nanos_opt().unwrap_or_default();
    let temporary = TempFile(directory.join(format!("import-{stamp}-{sequence}.tmp")));
    let mut file = tokio::fs::File::create(&temporary.0)
        .await
        .map_err(ApiError::internal)?;
    let mut stream = body.into_data_stream();
    let mut received = 0_u64;
    while let Some(chunk) = stream.next().await {
        let chunk = chunk.map_err(|_| ApiError::bad_request("The upload was interrupted."))?;
        received += chunk.len() as u64;
        if received > limit {
            return Err(ApiError::new(
                StatusCode::PAYLOAD_TOO_LARGE,
                "archive_too_large",
                format!(
                    "This archive is larger than the {} this server imports. An administrator can raise REPOMEMO_MAX_IMPORT_MB.",
                    format_bytes(limit)
                ),
            ));
        }
        file.write_all(&chunk).await.map_err(ApiError::internal)?;
    }
    file.flush().await.map_err(ApiError::internal)?;
    if received == 0 {
        return Err(ApiError::bad_request("Send the archive file as the request body."));
    }
    Ok(temporary)
}

async fn remove_stale(directory: &FsPath) {
    let Ok(mut entries) = tokio::fs::read_dir(directory).await else {
        return;
    };
    while let Ok(Some(entry)) = entries.next_entry().await {
        let old = entry
            .metadata()
            .await
            .ok()
            .and_then(|metadata| metadata.modified().ok())
            .and_then(|modified| modified.elapsed().ok())
            .is_some_and(|age| age > STALE_AFTER);
        if old {
            let _ = tokio::fs::remove_file(entry.path()).await;
        }
    }
}

fn damaged(error: impl std::fmt::Display) -> ApiError {
    ApiError::bad_request(format!("This file is not a readable workspace archive: {error}"))
}

/// Reads and checks the archive; unless `dry_run`, stores its files and
/// creates the workspace.
async fn read_archive(
    state: &AppState,
    subject: &AuthenticatedSubject,
    query: &ImportQuery,
    path: &FsPath,
    progress: &Progress,
) -> Result<ArchiveImportReport, ApiError> {
    progress.stage("checking", 0);
    let file = std::fs::File::open(path).map_err(ApiError::internal)?;
    // The read runs on blocking threads; if this future is dropped (the request went away) the flag stops it.
    let cancel = Arc::new(AtomicBool::new(false));
    let _stop_when_dropped = CancelOnDrop(cancel.clone());
    let mut reader = EntryReader(Some(ArchiveReader::new(BufReader::new(file)).with_cancel(cancel)));

    let (name, bytes) = reader
        .next(MANIFEST_MAX_BYTES)
        .await?
        .ok_or_else(|| damaged("it is empty"))?;
    if name != ARCHIVE_MANIFEST_ENTRY {
        return Err(damaged("it does not start with a manifest"));
    }
    let manifest: ArchiveManifest =
        serde_json::from_slice(&bytes).map_err(|_| damaged("its manifest cannot be read"))?;
    let mut problems = manifest.check().problems;
    if !problems.is_empty() {
        // Nothing else in it can be trusted to mean what this server expects.
        return Ok(report(&manifest, None, problems, Vec::new(), Vec::new(), query.dry_run));
    }

    // A small file that claims to hold something huge is refused before any of it is unpacked, and
    // what the manifest claims is also the most any entry may unpack to.
    let compressed = std::fs::metadata(path).map(|metadata| metadata.len()).unwrap_or(0);
    let declared = manifest.data_bytes.saturating_add(manifest.blob_bytes());
    let allowed = compressed.saturating_mul(MAX_EXPANSION).max(EXPANSION_ALLOWANCE);
    if declared > allowed {
        return Ok(report(
            &manifest,
            None,
            vec![format!(
                "The file is {} but claims to hold {} once unpacked, more than the {MAX_EXPANSION} to 1 a real archive reaches. It was refused as a possible compression bomb.",
                format_bytes(compressed),
                format_bytes(declared)
            )],
            Vec::new(),
            Vec::new(),
            query.dry_run,
        ));
    }

    // Everything else in the archive may unpack to what the manifest declares and one part in a hundred more.
    reader.limit_unpacked(declared.saturating_add(declared / 100));
    let (name, bytes) = reader
        .next(manifest.data_bytes.min(DATA_MAX_BYTES))
        .await?
        .ok_or_else(|| damaged("its data is missing"))?;
    if name != ARCHIVE_DATA_ENTRY {
        return Err(damaged("its data does not follow its manifest"));
    }
    if bytes.len() as u64 != manifest.data_bytes || StorageEngine::content_hash(&bytes) != manifest.data_sha256 {
        return Err(damaged(
            "its data does not match its checksum, so it was damaged or changed",
        ));
    }
    let mut data: WorkspaceArchiveData =
        serde_json::from_slice(&bytes).map_err(|_| damaged("its data cannot be read"))?;
    drop(bytes);
    let check = data.check();
    problems.extend(check.problems);
    let mut warnings = check.warnings;
    // The workspace's template is rechecked here (V0.6.28): an organization's own template is never carried into another
    // organization, and one this server lacks leaves the workspace on General. Either way the person is told.
    if let Some(reference) = data
        .workspace
        .settings
        .get("template")
        .and_then(repomemo_domain::WorkspaceTemplateRef::from_setting)
    {
        if query.workspace_id.is_none() && !template_usable(state, &reference.id, &query.organization_id) {
            warnings.push(format!(
                "The workspace used the template {}, which this organization does not have. It starts on General.",
                reference.id
            ));
        }
    }

    // Every file a record names has to be listed, and listed once.
    let mut expected: HashMap<&str, u64> = HashMap::new();
    for blob in &manifest.blobs {
        if expected.insert(blob.hash.as_str(), blob.size_bytes).is_some() {
            problems.push(format!("The file {} is listed twice.", blob.hash));
        }
    }
    let unlisted = data
        .stored_files()
        .iter()
        .filter(|(hash, _)| !expected.contains_key(hash))
        .count();
    if unlisted > 0 {
        problems.push(format!(
            "{unlisted} file(s) are missing from the archive's list of stored files."
        ));
    }
    // Into a workspace that is there goes only what it does not have. The archive's own counts and people are still what it says.
    let whole = report(
        &manifest,
        Some(&data),
        Vec::new(),
        Vec::new(),
        Vec::new(),
        query.dry_run,
    );
    let mut known = ArchiveMatches::default();
    let mut merge = Vec::new();
    if let Some(workspace_id) = query.workspace_id.as_deref().filter(|_| problems.is_empty()) {
        // shortcut: what someone adds while the archive's files are read is not seen, and may then be there twice; compare again
        // inside the write if that ever matters
        let current = state.storage.export_workspace_data(workspace_id).await;
        (known, merge) = data.keep_new(&current.map_err(map_storage_error)?);
    }
    let answer = |problems: Vec<String>, warnings: Vec<String>, merge: Vec<ArchiveMergeKind>| ArchiveImportReport {
        ok: problems.is_empty(),
        problems,
        warnings,
        merge,
        ..whole.clone()
    };
    let needed: HashSet<String> = data.stored_files().iter().map(|(hash, _)| (*hash).to_owned()).collect();
    let incoming = manifest
        .blobs
        .iter()
        .filter(|blob| needed.contains(&blob.hash))
        .map(|blob| blob.size_bytes)
        .sum();
    match query.workspace_id.as_deref() {
        Some(workspace_id) => {
            if let Err(error) = crate::quotas::check_incoming(state, subject, workspace_id, incoming, false).await {
                problems.push(error.message);
            }
        }
        None => problems.extend(room_problems(state, incoming)),
    }
    if !problems.is_empty() {
        return Ok(answer(problems, warnings, merge));
    }

    // The stored files: each checked against the hash it is named by, and
    // kept unless this is a dry run.
    let mut mimes: HashMap<&str, &str> = HashMap::new();
    for artifact in &data.artifacts {
        if let Some(mime) = artifact.mime_type.as_deref() {
            mimes.entry(artifact.content_hash.as_str()).or_insert(mime);
        }
    }
    for version in &data.versions {
        if let Some(mime) = version.mime_type.as_deref() {
            mimes.entry(version.content_hash.as_str()).or_insert(mime);
        }
    }
    let mut seen = HashSet::new();
    let mut read = 0_u64;
    let budget = manifest.blob_bytes();
    progress.stage("storing_files", budget);
    while let Some((name, bytes)) = reader.next(budget.min(BLOB_MAX_BYTES)).await? {
        let Some(hash) = name.strip_prefix(ARCHIVE_BLOB_PREFIX) else {
            problems.push(format!(
                "The archive holds {name}, which this server does not know. An archive carries only what the export writes."
            ));
            break;
        };
        let Some(size) = expected.get(hash) else {
            problems.push(format!("The archive holds a file ({hash}) its manifest does not list."));
            break;
        };
        read += bytes.len() as u64;
        progress.advance(read);
        if read > budget || bytes.len() as u64 != *size || StorageEngine::content_hash(&bytes) != hash {
            problems.push(format!(
                "The stored file {hash} does not match its checksum, so it was damaged or changed."
            ));
            break;
        }
        if seen.insert(hash.to_owned()) && !query.dry_run && needed.contains(hash) {
            state
                .storage
                .store_blob(hash, &bytes, mimes.get(hash).copied())
                .await
                .map_err(ApiError::internal)?;
        }
    }
    if problems.is_empty() {
        let missing = expected.keys().filter(|hash| !seen.contains(**hash)).count();
        if missing > 0 {
            problems.push(format!(
                "{missing} stored file(s) listed in the manifest are not in the archive."
            ));
        }
    }
    if !problems.is_empty() || query.dry_run {
        return Ok(answer(problems, warnings, merge));
    }

    // The sizes the records state are the sizes of the files that were just read and checked.
    let corrected = data.use_stored_sizes(&expected);
    if corrected > 0 {
        warnings.push(format!(
            "{corrected} size(s) stated in the archive did not match the stored file and were corrected."
        ));
    }
    progress.stage("writing_records", 0);
    let mut finished = write_records(state, subject, query, &data, &known, progress).await?;
    warnings.append(&mut finished.warnings);
    Ok(ArchiveImportReport {
        widened_citations: finished.widened,
        workspace: finished.workspace,
        ..answer(problems, warnings, merge)
    })
}

/// Whether a workspace of the organization can use the template: the server has it and it is not another organization's.
fn template_usable(state: &AppState, template_id: &str, organization_id: &str) -> bool {
    state.core.template_catalogue().get(template_id).is_some()
        && state.core.template_allowed(template_id, Some(organization_id))
}

fn report(
    manifest: &ArchiveManifest,
    data: Option<&WorkspaceArchiveData>,
    problems: Vec<String>,
    warnings: Vec<String>,
    merge: Vec<ArchiveMergeKind>,
    dry_run: bool,
) -> ArchiveImportReport {
    ArchiveImportReport {
        dry_run,
        ok: problems.is_empty(),
        workspace_name: manifest.workspace_name.clone(),
        archive_format_version: manifest.format_version,
        source_version: manifest.app_version.clone(),
        exported_at: manifest.created_at.clone(),
        counts: manifest.counts.clone(),
        total_bytes: manifest.blob_bytes(),
        people: data.map(WorkspaceArchiveData::people).unwrap_or_default(),
        problems,
        warnings,
        widened_citations: 0,
        workspace: None,
        merge,
    }
}

/// Whether the archive's files fit: in a workspace's allowance and on the disk.
fn room_problems(state: &AppState, incoming: u64) -> Vec<String> {
    let settings = state.settings();
    let mut problems = Vec::new();
    if settings.workspace_storage_mb > 0 && incoming > settings.workspace_storage_mb * MIB {
        problems.push(format!(
            "The archive holds {} of files, more than the {} a workspace may hold on this server.",
            format_bytes(incoming),
            format_bytes(settings.workspace_storage_mb * MIB)
        ));
    }
    if settings.disk_floor_mb > 0 {
        let free = free_disk_bytes(state.storage.data_dir());
        if free.is_some_and(|free| free < settings.disk_floor_mb * MIB + incoming) {
            problems.push("The server does not have the disk space to store this archive's files.".to_owned());
        }
    }
    problems
}

struct Created {
    /// The new workspace; none when the archive went into one that was there.
    workspace: Option<repomemo_domain::SharedWorkspace>,
    widened: u64,
    /// What the import left out or changed, said to the person who imported (V0.9.85).
    warnings: Vec<String>,
}

/// The workspace's CAIRN model settings from an archive: each model is matched to this server's catalog by the name its server knows
/// it by and its purpose, and one that is not here is dropped with a warning. A model the organization does not offer is dropped too.
async fn import_cairn_settings(
    state: &AppState,
    subject: &AuthenticatedSubject,
    workspace_id: &str,
    data: &WorkspaceArchiveData,
) -> Vec<String> {
    let Some(cairn) = data.cairn.as_ref() else {
        return Vec::new();
    };
    let mut warnings = Vec::new();
    let catalog = state.storage.list_cairn_models(None).await.unwrap_or_default();
    let organization = match state.storage.workspace_organization(workspace_id).await {
        Ok(Some(id)) => state.storage.get_organization_cairn_settings(&id).await.ok(),
        _ => None,
    };
    let mut find = |reference: &repomemo_domain::ArchiveModelRef| -> Option<String> {
        let found = catalog
            .iter()
            .find(|model| model.model_id == reference.model && model.purpose == reference.purpose)
            .filter(|model| {
                organization
                    .as_ref()
                    .filter(|settings| settings.version > 0)
                    .is_none_or(|settings| settings.policy.enabled_model_ids.contains(&model.id))
            });
        if found.is_none() {
            warnings.push(format!(
                "The model {} is not offered by this server's catalog or this organization, so the workspace does not offer it.",
                reference.model
            ));
        }
        found.map(|model| model.id.clone())
    };
    let offered: Vec<String> = cairn.offered_models.iter().filter_map(&mut find).collect();
    let default = cairn
        .default_model
        .as_ref()
        .and_then(&mut find)
        .filter(|id| offered.contains(id));
    // Nothing to keep: the workspace offers what its organization offers, as a new one does.
    if offered.is_empty() {
        if !cairn.offered_models.is_empty() {
            warnings.push("None of the models the archive's workspace offered are here, so this workspace offers its organization's models.".to_owned());
        }
        return warnings;
    }
    let policy = repomemo_storage::WorkspaceCairnPolicy {
        offered_model_ids: offered,
        default_model_id: default,
        model_roles: Default::default(),
        guardrails: Default::default(),
        welcome: Default::default(),
    };
    if let Err(error) = state
        .storage
        .save_workspace_cairn_settings(workspace_id, 0, &policy, Some(&subject.user_id))
        .await
    {
        tracing::error!(error = %error, workspace_id, "The CAIRN model settings of an archive could not be saved");
    }
    warnings
}

/// Writes the records into the workspace that was asked for, or into a new one.
async fn write_records(
    state: &AppState,
    subject: &AuthenticatedSubject,
    query: &ImportQuery,
    data: &WorkspaceArchiveData,
    known: &ArchiveMatches,
    progress: &Progress,
) -> Result<Created, ApiError> {
    let (workspace, workspace_id) = match &query.workspace_id {
        Some(workspace_id) => (None, workspace_id.clone()),
        None => {
            let name = query
                .name
                .as_deref()
                .map(str::trim)
                .filter(|name| !name.is_empty())
                .unwrap_or(data.workspace.name.as_str());
            let workspace = state
                .storage
                .create_shared_workspace(&subject.user_id, &query.organization_id, name)
                .await
                .map_err(map_storage_error)?;
            let id = workspace.workspace.id.clone();
            // shortcut: a stop between these two lines leaves an empty workspace; the note would have to be in the database
            progress.made(&id)?;
            (Some(workspace), id)
        }
    };
    let imported = match state
        .storage
        .merge_workspace_data(&workspace_id, &subject.user_id, data, known)
        .await
    {
        Ok(imported) => imported,
        Err(error) => {
            // The records are one transaction, so a workspace that was there is as it was.
            if workspace.is_none() {
                return Err(ApiError::internal(error));
            }
            // Nothing of a failed import stays; when even the removal fails, the log names what is left (V0.11.433).
            if let Err(cleanup) = state.storage.delete_workspace(&workspace_id).await {
                tracing::error!(
                    workspace_id = %workspace_id,
                    error = %cleanup,
                    "A failed import left a workspace that could not be removed; delete it by hand"
                );
            }
            return Err(ApiError::internal(error));
        }
    };
    // A template reference the organization cannot use is dropped, so another organization's template never applies.
    if let Some(reference) = data
        .workspace
        .settings
        .get("template")
        .and_then(repomemo_domain::WorkspaceTemplateRef::from_setting)
    {
        if !template_usable(state, &reference.id, &query.organization_id) {
            let _ = state.core.set_workspace_template(&workspace_id, None, None).await;
        }
    }

    // Passages can be found again once their file is indexed; do that for the
    // cited files now, and let the rest of the workspace index in the background.
    let mut widened = 0_u64;
    let mut cited: Vec<&str> = imported
        .pending_passages
        .iter()
        .map(|passage| passage.artifact_id.as_str())
        .collect::<HashSet<_>>()
        .into_iter()
        .collect();
    cited.sort_unstable();
    let mut chunks_by_file = HashMap::new();
    for artifact_id in cited.into_iter().take(INLINE_INDEX_FILES) {
        if state.core.index_artifact(artifact_id.to_owned()).await.is_ok() {
            if let Ok(chunks) = state.storage.list_chunks_for_artifact(artifact_id).await {
                chunks_by_file.insert(artifact_id.to_owned(), chunks);
            }
        }
    }
    for passage in &imported.pending_passages {
        let found = chunks_by_file.get(&passage.artifact_id).and_then(|chunks| {
            chunks
                .iter()
                .find(|chunk| chunk.content_hash == passage.chunk.content_hash)
                .or_else(|| {
                    chunks.iter().find(|chunk| {
                        passage.chunk.start_line.is_some()
                            && chunk.start_line == passage.chunk.start_line
                            && chunk.end_line == passage.chunk.end_line
                    })
                })
        });
        if found.is_none() {
            widened += 1;
        }
        let linked = state
            .storage
            .link_imported_citation(
                &workspace_id,
                &passage.card_id,
                &passage.artifact_id,
                found.map(|chunk| chunk.id.as_str()),
                passage.confidence,
            )
            .await;
        if let Err(error) = linked {
            tracing::error!(error = %error, workspace_id, "A citation could not be linked after an import");
        }
    }
    // Files were stored as indexed as of their last change; this builds their index.
    state.index_queue.resume_pending().await;

    tracing::info!(target: "audit", user_id = %subject.user_id, workspace_id = %workspace_id, "Workspace imported");
    record_workspace_activity(
        state,
        &workspace_id,
        &subject.user_id,
        "workspace_imported",
        "workspace",
        Some(&workspace_id),
        format!(
            "{} an archive: {} files, {} memory cards, {} tasks, {} comments.",
            if workspace.is_some() {
                "Imported the workspace from"
            } else {
                "Added what was new in"
            },
            data.artifacts.len(),
            data.memory_cards.len(),
            data.tasks.len(),
            data.comments.len()
        ),
    )
    .await;
    let warnings = import_cairn_settings(state, subject, &workspace_id, data).await;
    Ok(Created {
        workspace,
        widened,
        warnings,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_kept_import_is_noted_beside_its_archive_until_it_ends() {
        let folder = std::env::temp_dir().join(format!("repomemo-kept-{}", uuid::Uuid::new_v4()));
        std::fs::create_dir_all(&folder).unwrap();
        let archive = folder.join("import-1-0.tmp");
        std::fs::write(&archive, b"archive").unwrap();
        let archive = TempFile(archive).keep();
        assert!(archive.exists(), "a kept file outlives the request");
        let query = ImportQuery {
            organization_id: "org".to_owned(),
            workspace_id: None,
            dry_run: false,
            name: None,
            background: true,
        };
        let note = KeptImport {
            id: "job".to_owned(),
            user_id: "ada".to_owned(),
            query,
            starts: 1,
            workspace_id: None,
        };
        note.save(&archive).unwrap();
        let progress = Progress {
            jobs: ImportJobs::default(),
            id: None,
            kept: Some(archive.clone()),
        };
        progress.made("workspace").unwrap();
        let read = KeptImport::read(&KeptImport::path(&archive)).unwrap();
        assert_eq!(
            (read.id.as_str(), read.workspace_id.as_deref()),
            ("job", Some("workspace"))
        );
        KeptImport::forget(&archive);
        assert_eq!(std::fs::read_dir(&folder).unwrap().count(), 0);
        let _ = std::fs::remove_dir_all(folder);
    }

    #[test]
    fn a_person_has_one_import_at_a_time_and_the_server_a_few_and_only_the_owner_reads_a_job() {
        let jobs = ImportJobs::default();
        let first = jobs.start("ada").unwrap();
        assert_eq!(
            jobs.start("ada").unwrap_err().status,
            StatusCode::CONFLICT,
            "one at a time for a person"
        );
        let second = jobs.start("grace").unwrap();
        let busy = jobs.start("alan").unwrap_err();
        assert_eq!(
            busy.status,
            StatusCode::TOO_MANY_REQUESTS,
            "the limit of the whole server"
        );
        assert_ne!(first, second);
        assert!(first.len() >= 32, "an id nobody guesses");

        // Only the person who started it reads it, or a system administrator.
        assert!(jobs.status_for(&first, "ada", false).is_some());
        assert!(jobs.status_for(&first, "grace", false).is_none());
        assert!(jobs.status_for(&first, "grace", true).is_some());
        assert!(jobs.status_for("not-a-job", "ada", true).is_none());

        // Finishing frees the person and the room, and the answer stays to be read.
        jobs.finish(&first, None, Some("It failed.".to_owned()));
        let done = jobs.status_for(&first, "ada", false).unwrap();
        assert_eq!(
            (done.status, done.stage, done.error.as_deref()),
            ("failed", "finished", Some("It failed."))
        );
        let again = jobs.start("ada").unwrap();
        assert_ne!(again, first);
        jobs.finish(&second, None, None);
        assert_eq!(jobs.status_for(&second, "grace", false).unwrap().status, "done");
    }

    #[test]
    fn an_import_that_waits_for_its_answer_holds_a_place_until_it_ends() {
        let jobs = ImportJobs::default();
        let first = ImportSlot::take(&jobs, "ada").unwrap();
        let second = ImportSlot::take(&jobs, "grace").unwrap();
        // A third import at once, whoever sends it, is refused before its body is read.
        assert_eq!(
            ImportSlot::take(&jobs, "alan").err().unwrap().status,
            StatusCode::TOO_MANY_REQUESTS
        );
        // The place comes back when the import ends or its request goes away.
        drop(first);
        let third = ImportSlot::take(&jobs, "alan").unwrap();
        // A background job keeps its place, and its own finish gives it back.
        let id = second.keep();
        assert!(jobs.status_for(&id, "grace", false).is_some());
        drop(third);
        jobs.finish(&id, None, None);
        assert!(ImportSlot::take(&jobs, "ada").is_ok());
    }

    #[test]
    fn progress_is_reported_by_stage_and_a_finished_job_fills_its_bar() {
        let jobs = ImportJobs::default();
        let id = jobs.start("ada").unwrap();
        let progress = Progress {
            jobs: jobs.clone(),
            id: Some(id.clone()),
            kept: None,
        };
        let now = || jobs.status_for(&id, "ada", false).unwrap();
        assert_eq!((now().stage, now().progress_total), ("checking", 0));
        progress.stage("storing_files", 1_000);
        progress.advance(250);
        assert_eq!(
            (now().stage, now().progress_current, now().progress_total),
            ("storing_files", 250, 1_000)
        );
        progress.advance(1_000);
        assert_eq!(now().progress_current, 1_000);
        // A new stage starts again from nothing; finishing fills the bar.
        progress.stage("writing_records", 0);
        assert_eq!((now().stage, now().progress_current), ("writing_records", 0));
        jobs.finish(&id, None, None);
        assert_eq!((now().status, now().stage), ("done", "finished"));
        // An import that waits for its answer reports nothing, anywhere.
        let silent = Progress::none();
        silent.stage("storing_files", 5);
        silent.advance(5);
    }

    #[test]
    fn finished_jobs_are_kept_five_to_a_person_and_a_hundred_in_all() {
        let jobs = ImportJobs::default();
        // One person checks archives one after the other: only the newest five reports stay.
        let mut ids = Vec::new();
        for _ in 0..8 {
            let id = jobs.start("ada").unwrap();
            jobs.finish(&id, None, None);
            ids.push(id);
            std::thread::sleep(std::time::Duration::from_millis(2));
        }
        let kept: Vec<bool> = ids
            .iter()
            .map(|id| jobs.status_for(id, "ada", false).is_some())
            .collect();
        assert_eq!(kept, vec![false, false, false, true, true, true, true, true]);
        // Another person's jobs are their own to keep, and a running job is never dropped.
        let running = jobs.start("grace").unwrap();
        let other = jobs.start("grace").unwrap_err();
        assert_eq!(other.status, StatusCode::CONFLICT);
        assert!(jobs.status_for(&running, "grace", false).is_some());
        jobs.finish(&running, None, None);
        assert!(jobs.status_for(&ids[7], "ada", false).is_some());
        assert!(jobs.status_for(&running, "grace", false).is_some());

        // The whole server keeps a hundred, whoever they belong to.
        let many = ImportJobs::default();
        let mut first = None;
        for person in 0..130 {
            let owner = format!("person-{person}");
            let id = many.start(&owner).unwrap();
            many.finish(&id, None, None);
            first.get_or_insert((owner, id));
            std::thread::sleep(std::time::Duration::from_millis(1));
        }
        let (owner, id) = first.unwrap();
        assert!(
            many.status_for(&id, &owner, false).is_none(),
            "the oldest of them is gone"
        );
        let left = (0..130)
            .filter(|person| {
                let owner = format!("person-{person}");
                many.lock().values().any(|job| job.owner == owner)
            })
            .count();
        assert_eq!(left, FINISHED_IN_ALL);
    }
}
