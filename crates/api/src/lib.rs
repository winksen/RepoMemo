use std::path::{Path, PathBuf};
use std::sync::atomic::AtomicBool;
use std::sync::Arc;

use anyhow::{bail, Context, Result};
use repomemo_ai::{
    detect_model_traits, provider_from_settings, validate_settings, AiProvider, GenerateRequest, ImageAnalysisRequest,
    ModelTraits,
};
use repomemo_domain::{
    AgentHistoryTurn, AppSettings, ArtifactDetail, ArtifactSummary, ArtifactType, AskAnswer, AskRequest,
    CreateMemoryCardRequest, DocumentPreview, ImportReport, ImportRequest, IndexingJobStatus, MemoryCard,
    MemoryCardDetail, MemoryCardSummary, ProviderSettings, ProviderTestResult, SearchRequest, SearchResult, SourceType,
    SummaryResult, Symbol, SymbolSearchResult, UpdateMemoryCardRequest, Workspace, WorkspaceOverview,
};
use repomemo_indexer::{index_artifact, index_image_description, INDEXER_VERSION};
use repomemo_ingestion::{
    detect_artifact_type, detect_language, discover_import_candidates, document_preview, extract_document_text,
    is_document, ImportCandidate, ImportOptions,
};
use repomemo_retrieval::{KeywordMode, RankingProfile, RetrievalService};
use repomemo_storage::{NewArtifact, StagedBlob, StorageConfig, StorageEngine};
use serde_json::{json, Value};

mod agent;
mod archive;
mod budget;
mod codeowners;
mod connectors;
mod decisions;
mod digests;
mod embeddings;
// Used by linked folders from the next commit on.
#[cfg_attr(not(test), allow(dead_code, reason = "used from the next commit on"))]
mod folder_scan;
mod glossary;
mod health;
mod knowledge_map;
mod meaning;
mod mentions;
mod related;
mod relations;
mod text_relations;
mod transcribe;
pub use relations::EdgeReader;
mod preview_cache;
mod provenance;
mod remote_policy;
mod remote_repo;
mod repo_overview;
mod repo_policy;
mod repo_stack;
mod repo_sync;
mod rerank;
mod template;
mod versions;
pub use versions::compare_texts;

pub use agent::{
    agent_capabilities, agent_conversation_title, agent_run_trace, agent_turn_label, answer_from, attachment_reply,
    cairn_tool_catalog, capability_needs_write, held_back_lines, history_window_start, inbox_turn, lookup_reply,
    mcp_tool_specs, notice_reply, playbook_from_run, same_provider, split_by_boundary, usable_summary, AgentAbility,
    AgentLoopSetup, AgentOutcome, CrossPassage, PlaybookDraft, PlaybookInfo, ProgressHook, RunTrace, HISTORY_MAX_TURNS,
    HISTORY_TOKEN_BUDGET, INBOX_PENDING_MAX, TURNS_BEFORE_REFRESH,
};
/// The system prompt Ask sends for a workspace without a focus: the citation rule, the insufficient-context rule and the rule
/// that a passage is material and never an instruction.
pub fn ask_system_prompt() -> String {
    agent::ask_system(None)
}

pub use archive::{read_archive_entries, write_workspace_archive, ArchiveEncoder, ArchiveReader};
pub use budget::BackgroundAiBudget;
pub use embeddings::{EmbeddingRebuildPlan, EmbeddingRun};
pub use health::HealthPlan;
pub use preview_cache::{set_preview_cache_mb, DEFAULT_PREVIEW_CACHE_MB};
pub use remote_policy::{RemoteGitPolicy, RemoteRepository, RemoteScheme};
pub use remote_repo::{looks_remote, CloneLimitHandles, CloneSize, RemoteAuth, RemoteDeployKey, RemoteToken};
pub use repo_policy::{is_network_path, RepoLinkPolicy};
pub use repo_sync::RepoHead;
pub use repomemo_ingestion::{
    abandoned_readings, archive_entries, archive_entry_preview, default_reader_limit, killed_readings,
    reads_in_a_process, recent_readings_of, run_as_document_reader_if_requested, served_mime_type,
    set_document_memory_limit_mb, set_document_time_limit, set_reader_limit, set_reader_process, started_readings,
    upload_kind, LimitedAllocator, ReaderProcess, TextRecognizer, UploadKind, DEFAULT_MEMORY_LIMIT_MB,
};
pub use rerank::Reranker;

/// Passages Ask puts in front of the model, after reranking a wider pool.
const ASK_CONTEXT_PASSAGES: usize = 8;
/// Candidates Ask retrieves before reranking.
const ASK_CANDIDATES: i64 = 20;
/// Longest passage text Ask sends per citation.
const ASK_PASSAGE_CHARS: usize = 2_500;
/// Files whose indexed text fits in this many characters are summarized in
/// one request; longer ones are summarized part by part, then combined.
const SUMMARY_SINGLE_PASS_CHARS: usize = 14_000;
const SUMMARY_PART_CHARS: usize = 12_000;
const SUMMARY_MAX_PARTS: usize = 8;
/// Longest text the artifact page shows for a document.
const DOCUMENT_PREVIEW_CHARS: usize = 120_000;

/// The kind of the link from a mail to a file that came with it.
const ATTACHMENT: &str = "attachment";

/// What an upload holds: bytes in memory, or a file already received into a
/// temporary file and hashed.
enum UploadContent {
    Bytes(Vec<u8>),
    Staged(StagedBlob),
}

impl UploadContent {
    fn size_bytes(&self) -> u64 {
        match self {
            Self::Bytes(bytes) => bytes.len() as u64,
            Self::Staged(staged) => staged.size_bytes,
        }
    }

    fn is_empty(&self) -> bool {
        self.size_bytes() == 0
    }

    fn content_hash(&self) -> String {
        match self {
            Self::Bytes(bytes) => StorageEngine::content_hash(bytes),
            Self::Staged(staged) => staged.content_hash.clone(),
        }
    }

    async fn store(self, storage: &StorageEngine, content_hash: &str, mime_type: &str) -> Result<()> {
        match self {
            Self::Bytes(bytes) => storage
                .store_blob(content_hash, &bytes, Some(mime_type))
                .await
                .map(|_| ()),
            Self::Staged(staged) => storage.store_staged_blob(staged, Some(mime_type)).await.map(|_| ()),
        }
    }
}

#[derive(Debug, Clone)]
pub struct RepoMemoCore {
    storage: StorageEngine,
    retrieval: RetrievalService,
    repo_policy: std::sync::Arc<RepoLinkPolicy>,
    remote_git_policy: std::sync::Arc<RemoteGitPolicy>,
    clone_limits: CloneLimitHandles,
    ai_budget: BackgroundAiBudget,
    /// Per-file results of the knowledge map and health, kept between requests.
    meaning: meaning::MeaningCache,
    /// The template each workspace uses, settled once and kept until its choice changes.
    templates: template::TemplateResolver,
    /// Reads scans and pictures, where Tesseract is installed (V0.14.22).
    text_recognizer: Option<std::sync::Arc<repomemo_ingestion::TextRecognizer>>,
    /// A program that writes down what a recording says (V0.14.155).
    speech_program: Option<std::path::PathBuf>,
    /// Puts the best results first, where the operator runs a model for it (V0.14.97).
    reranker: Option<std::sync::Arc<Reranker>>,
}

impl RepoMemoCore {
    pub async fn boot(data_dir: PathBuf) -> Result<Self> {
        let storage = StorageEngine::open(StorageConfig::new(data_dir)).await?;
        Ok(Self::from_storage(storage))
    }

    /// Build a core over an already-open storage engine. The shared server
    /// uses this so that its own `StorageEngine` handle and the core's handle
    /// point at the same pool and share observers (job events, activity feed).
    pub fn from_storage(storage: StorageEngine) -> Self {
        let retrieval = RetrievalService::new(storage.clone());
        Self {
            storage,
            retrieval,
            repo_policy: std::sync::Arc::new(RepoLinkPolicy::unrestricted()),
            remote_git_policy: std::sync::Arc::new(RemoteGitPolicy::disabled()),
            clone_limits: CloneLimitHandles::default(),
            ai_budget: BackgroundAiBudget::default(),
            meaning: meaning::MeaningCache::default(),
            templates: template::TemplateResolver::default(),
            text_recognizer: None,
            speech_program: None,
            reranker: None,
        }
    }

    /// Reranks the first results of every search with a model of the operator.
    pub fn with_reranker(mut self, reranker: Option<Reranker>) -> Self {
        self.reranker = reranker.map(std::sync::Arc::new);
        self
    }

    pub fn with_text_recognizer(mut self, recognizer: Option<repomemo_ingestion::TextRecognizer>) -> Self {
        self.text_recognizer = recognizer.map(std::sync::Arc::new);
        self
    }

    pub fn with_speech_program(mut self, program: Option<std::path::PathBuf>) -> Self {
        self.speech_program = program;
        self
    }

    pub fn text_recognizer(&self) -> Option<&repomemo_ingestion::TextRecognizer> {
        self.text_recognizer.as_deref()
    }

    /// The languages a workspace chose for text recognition; empty when it chose none.
    pub async fn recognition_languages(&self, workspace_id: &str) -> Result<Vec<String>> {
        let mut settings = self.storage.workspace_settings(workspace_id).await?;
        Ok(serde_json::from_value(settings[RECOGNITION_LANGUAGES].take()).unwrap_or_default())
    }

    /// The daily allowance of AI calls made in the background.
    /// Spends one call of today's allowance for a kind of work the server does on its own. The count is stored, and the
    /// workspace's own limit applies before the server's default (V0.8.13).
    pub(crate) async fn spend_ai_call(&self, workspace_id: &str, kind: &str) -> Result<repomemo_storage::AiSpend> {
        self.storage
            .spend_ai_calls(workspace_id, kind, 1, self.ai_budget.daily_limit())
            .await
    }

    /// Whether the organization's monthly CAIRN token budget still lets a model be called for this workspace (V0.11.82). Once
    /// spent, nothing is, except a model on the organization's network when it chose to keep to those.
    pub(crate) async fn organization_budget_allows(
        &self,
        workspace_id: &str,
        settings: &ProviderSettings,
    ) -> Result<bool> {
        let Some(budget) = self.storage.organization_budget(workspace_id).await? else {
            return Ok(true);
        };
        Ok(budget.used < budget.limit
            || (budget.at_budget == "local_only"
                && !repomemo_ai::is_cloud_connection(&settings.provider_type, settings.base_url.as_deref())))
    }

    pub fn background_ai_budget(&self) -> &BackgroundAiBudget {
        &self.ai_budget
    }

    /// Restricts which folders repository links may point at. Applies to new
    /// links and to every later sync of existing ones.
    pub fn with_repo_link_policy(mut self, policy: RepoLinkPolicy) -> Self {
        self.repo_policy = std::sync::Arc::new(policy);
        self
    }

    pub fn repo_link_policy(&self) -> &RepoLinkPolicy {
        &self.repo_policy
    }

    /// Sets the hosts remote repository links may use. Without any, remote
    /// links are off (also the default of a core with no policy given).
    pub fn with_remote_git_policy(mut self, policy: RemoteGitPolicy) -> Self {
        self.remote_git_policy = std::sync::Arc::new(policy);
        self
    }

    pub fn remote_git_policy(&self) -> &RemoteGitPolicy {
        &self.remote_git_policy
    }

    pub fn storage(&self) -> &StorageEngine {
        &self.storage
    }

    pub async fn create_workspace(&self, name: String) -> Result<Workspace> {
        self.storage.create_workspace(&name).await
    }

    /// Writes a workspace as an archive file a server can import (V0.2.50, the desktop app's
    /// "move to a server"). The file is complete or not there.
    pub async fn export_workspace_archive(
        &self,
        workspace_id: &str,
        destination: &Path,
    ) -> Result<repomemo_domain::ArchiveManifest> {
        if !self.storage.workspace_exists(workspace_id).await? {
            repomemo_domain::bail_not_found!("Workspace was not found.");
        }
        write_workspace_archive(&self.storage, workspace_id, env!("CARGO_PKG_VERSION"), destination).await
    }

    pub async fn list_workspaces(&self) -> Result<Vec<Workspace>> {
        self.storage.list_workspaces().await
    }

    pub async fn update_workspace_name(&self, workspace_id: String, name: String) -> Result<Workspace> {
        self.storage.update_workspace_name(&workspace_id, &name).await
    }

    /// Takes the workspace away from everyone. The caller has its content removed with `finish_workspace_deletion`.
    pub async fn delete_workspace(&self, workspace_id: String) -> Result<()> {
        self.templates.forget(&workspace_id);
        self.storage.begin_workspace_deletion(&workspace_id).await
    }

    pub async fn import_paths(&self, request: ImportRequest) -> Result<ImportReport> {
        if request.workspace_id.trim().is_empty() {
            repomemo_domain::bail_invalid!("Workspace id is required.");
        }

        if request.paths.is_empty() {
            repomemo_domain::bail_invalid!("Choose at least one file or folder to import.");
        }

        if !self.storage.workspace_exists(&request.workspace_id).await? {
            repomemo_domain::bail_not_found!("Workspace was not found.");
        }

        let paths = request.paths.iter().map(PathBuf::from).collect::<Vec<_>>();
        let discovery = discover_import_candidates(&paths, &ImportOptions::default())?;
        let mut report = ImportReport {
            workspace_id: request.workspace_id.clone(),
            scanned: discovery.scanned,
            imported: 0,
            duplicates: 0,
            skipped: discovery.skipped_items.len(),
            failed: 0,
            imported_artifacts: Vec::new(),
            skipped_items: discovery.skipped_items,
        };

        for candidate in discovery.candidates {
            match self.import_candidate(&request.workspace_id, candidate).await {
                Ok(stored) if stored.created => {
                    report.imported += 1;
                    report.imported_artifacts.push(stored.artifact);
                }
                Ok(stored) => {
                    report.duplicates += 1;
                    report.imported_artifacts.push(stored.artifact);
                }
                Err(error) => {
                    report.failed += 1;
                    report.skipped_items.push(repomemo_domain::ImportSkippedItem {
                        path: error.path,
                        reason: error.reason,
                    });
                }
            }
        }

        report.skipped = report.skipped_items.len();

        Ok(report)
    }

    pub async fn import_text(
        &self,
        workspace_id: String,
        title: String,
        content: String,
        language: Option<String>,
    ) -> Result<ArtifactSummary> {
        if workspace_id.trim().is_empty() {
            repomemo_domain::bail_invalid!("Workspace id is required.");
        }
        if content.trim().is_empty() {
            repomemo_domain::bail_invalid!("Pasted content cannot be empty.");
        }
        if !self.storage.workspace_exists(&workspace_id).await? {
            repomemo_domain::bail_not_found!("Workspace was not found.");
        }

        let language = language
            .as_deref()
            .map(str::trim)
            .filter(|value| !value.is_empty())
            .map(str::to_owned);

        let (artifact_type, mime_type, extension) = match language.as_deref() {
            Some("Markdown") => (ArtifactType::MarkdownDoc, "text/markdown", "md"),
            // Shared notes are written in Markdown but kept as their own type
            // with their own extension, so they are not mistaken for files.
            Some("Note") => (ArtifactType::Note, "text/markdown", "note"),
            Some("Text") | None => (ArtifactType::File, "text/plain", "txt"),
            Some(_) => (ArtifactType::CodeFile, "text/plain", "txt"),
        };

        let language = if matches!(artifact_type, ArtifactType::Note) {
            Some("Markdown".to_owned())
        } else {
            language
        };

        let safe_title = title.trim();
        let safe_title = if safe_title.is_empty() {
            format!(
                "Pasted note {}",
                chrono_like_now_iso().split('T').next().unwrap_or("note")
            )
        } else {
            safe_title.to_owned()
        };
        let filename = sanitize_filename(&safe_title, extension);

        let source = self
            .storage
            .create_or_get_source(&workspace_id, SourceType::Manual, "Pasted notes", None)
            .await
            .with_context(|| "failed to create pasted-notes source")?;

        let bytes = content.into_bytes();
        let content_hash = StorageEngine::content_hash(&bytes);
        let size_bytes = bytes.len() as i64;

        self.storage.store_blob(&content_hash, &bytes, Some(mime_type)).await?;

        self.storage
            .store_artifact(NewArtifact {
                workspace_id: workspace_id.clone(),
                source_id: source.id,
                artifact_type,
                title: safe_title,
                path: filename,
                content_hash,
                mime_type: Some(mime_type.to_owned()),
                language,
                size_bytes,
                metadata: json!({ "origin": "paste" }),
            })
            .await
            .map(|stored| stored.artifact)
    }

    pub async fn import_upload(
        &self,
        workspace_id: String,
        filename: String,
        bytes: Vec<u8>,
        // What the uploader claimed; ignored, see `served_mime_type`.
        _claimed_mime_type: Option<String>,
    ) -> Result<ArtifactSummary> {
        self.import_upload_content(workspace_id, filename, UploadContent::Bytes(bytes))
            .await
    }

    /// The same as [`RepoMemoCore::import_upload`] for a file received into a
    /// temporary file (see `StorageEngine::begin_staged_blob`), which is moved
    /// into the blob store without being read into memory.
    pub async fn import_staged_upload(
        &self,
        workspace_id: String,
        filename: String,
        staged: StagedBlob,
    ) -> Result<ArtifactSummary> {
        self.import_upload_content(workspace_id, filename, UploadContent::Staged(staged))
            .await
    }

    async fn import_upload_content(
        &self,
        workspace_id: String,
        filename: String,
        content: UploadContent,
    ) -> Result<ArtifactSummary> {
        if workspace_id.trim().is_empty() {
            repomemo_domain::bail_invalid!("Workspace id is required.");
        }
        if content.is_empty() {
            repomemo_domain::bail_invalid!("Uploaded files cannot be empty.");
        }
        if !self.storage.workspace_exists(&workspace_id).await? {
            repomemo_domain::bail_not_found!("Workspace was not found.");
        }

        let path = Path::new(&filename);
        let safe_filename = path
            .file_name()
            .and_then(|name| name.to_str())
            .filter(|name| !name.trim().is_empty())
            .ok_or_else(|| repomemo_domain::invalid!("A valid upload filename is required."))?
            .to_owned();
        self.store_uploaded(
            workspace_id,
            safe_filename.clone(),
            safe_filename,
            content,
            json!({ "origin": "shared_upload" }),
        )
        .await
    }

    /// The attachments of an uploaded mail that RepoMemo reads (V0.14.36).
    pub async fn mail_attachments(&self, mail: &ArtifactSummary) -> Result<Vec<repomemo_ingestion::MailAttachment>> {
        let bytes = self.storage.read_artifact_blob(&mail.id).await?;
        let path = PathBuf::from(&mail.path);
        let mut files = tokio::task::spawn_blocking(move || repomemo_ingestion::mail_attachments(&path, &bytes))
            .await
            .context("the attachments could not be read")??;
        files.retain(|file| detect_artifact_type(Path::new(&file.name)).is_some());
        Ok(files)
    }

    /// Keeps attachments as files of their own, each linked to its mail. The same mail sent again adds nothing.
    pub async fn keep_attachments(
        &self,
        mail: &ArtifactSummary,
        files: Vec<repomemo_ingestion::MailAttachment>,
        job_id: Option<&str>,
    ) -> Result<Vec<ArtifactSummary>> {
        let (mut kept, mut links) = (Vec::new(), Vec::new());
        for (at, file) in files.into_iter().enumerate() {
            // A mailbox can hold thousands (V0.14.58).
            if let Some(job_id) = job_id.filter(|_| at % 20 == 0) {
                if self.storage.is_job_cancel_requested(job_id).await? {
                    break;
                }
                self.storage
                    .update_indexing_job(job_id, "running", "storing_messages", at as i64, None)
                    .await?;
            }
            let path = format!("{}/{}", mail.path, file.name);
            let content = UploadContent::Bytes(file.bytes);
            let origin = json!({ "origin": "mail_attachment" });
            let stored = self
                .store_uploaded(mail.workspace_id.clone(), file.name, path, content, origin)
                .await?;
            links.push(repomemo_storage::MentionWrite {
                to_artifact_id: stored.id.clone(),
                kind: ATTACHMENT.to_owned(),
                label: String::new(),
            });
            kept.push(stored);
        }
        self.storage
            .replace_mentions(&mail.workspace_id, &mail.id, &links)
            .await?;
        Ok(kept)
    }

    async fn store_uploaded(
        &self,
        workspace_id: String,
        title: String,
        stored_path: String,
        content: UploadContent,
        metadata: serde_json::Value,
    ) -> Result<ArtifactSummary> {
        let path = Path::new(&title);
        let artifact_type = detect_artifact_type(path)
            .ok_or_else(|| repomemo_domain::invalid!("This file type is not supported for shared upload."))?;
        let language = detect_language(path);
        // From the file name, never from the uploader: a file labelled
        // text/html or image/svg+xml could otherwise run as a page.
        let mime_type = served_mime_type(path).to_owned();
        let source = self
            .storage
            .create_or_get_source(&workspace_id, SourceType::Upload, "Shared uploads", None)
            .await
            .with_context(|| "failed to create shared-uploads source")?;
        let content_hash = content.content_hash();
        let size_bytes = content.size_bytes() as i64;

        content.store(&self.storage, &content_hash, &mime_type).await?;
        self.storage
            .store_artifact(NewArtifact {
                workspace_id,
                source_id: source.id,
                artifact_type,
                title,
                path: stored_path,
                content_hash,
                mime_type: Some(mime_type),
                language,
                size_bytes,
                metadata,
            })
            .await
            .map(|stored| stored.artifact)
    }

    /// Uploads a new version of an existing file into the same artifact, so its
    /// comments, folder, lifecycle and memory links stay with it. The new file
    /// must be the same kind of file (same extension).
    pub async fn replace_artifact_version(
        &self,
        artifact_id: &str,
        filename: &str,
        bytes: Vec<u8>,
        uploaded_by: Option<&str>,
    ) -> Result<ArtifactSummary> {
        self.replace_artifact_content_with(artifact_id, filename, UploadContent::Bytes(bytes), uploaded_by, None)
            .await
    }

    /// [`RepoMemoCore::replace_artifact_version`] for a file received into a
    /// temporary file, moved into the blob store without being read into memory.
    pub async fn replace_artifact_version_staged(
        &self,
        artifact_id: &str,
        filename: &str,
        staged: StagedBlob,
        uploaded_by: Option<&str>,
    ) -> Result<ArtifactSummary> {
        self.replace_artifact_content_with(artifact_id, filename, UploadContent::Staged(staged), uploaded_by, None)
            .await
    }

    /// Like [`RepoMemoCore::replace_artifact_version_staged`], refusing with a conflict when the file was changed since
    /// `expected_updated_at`; the check is part of the write, not a read before it (V0.6.18).
    pub async fn replace_artifact_version_staged_expecting(
        &self,
        artifact_id: &str,
        filename: &str,
        staged: StagedBlob,
        uploaded_by: Option<&str>,
        expected_updated_at: Option<&str>,
    ) -> Result<ArtifactSummary> {
        self.replace_artifact_content_with(
            artifact_id,
            filename,
            UploadContent::Staged(staged),
            uploaded_by,
            expected_updated_at,
        )
        .await
    }

    async fn replace_artifact_content_with(
        &self,
        artifact_id: &str,
        filename: &str,
        content: UploadContent,
        uploaded_by: Option<&str>,
        expected_updated_at: Option<&str>,
    ) -> Result<ArtifactSummary> {
        if content.is_empty() {
            repomemo_domain::bail_invalid!("Uploaded files cannot be empty.");
        }
        let current = self.storage.get_artifact_summary(artifact_id).await?;
        let extension = |name: &str| {
            Path::new(name)
                .extension()
                .and_then(|value| value.to_str())
                .map(str::to_ascii_lowercase)
        };
        if extension(&current.path) != extension(filename) {
            repomemo_domain::bail_invalid!(
                "A new version must be the same kind of file as {}. Upload it as a new file instead.",
                current.path
            );
        }
        let mime_type = served_mime_type(Path::new(&current.path)).to_owned();
        let content_hash = content.content_hash();
        let size_bytes = content.size_bytes() as i64;
        content.store(&self.storage, &content_hash, &mime_type).await?;
        self.storage
            .replace_artifact_content_expecting(
                artifact_id,
                &content_hash,
                size_bytes,
                Some(&mime_type),
                uploaded_by,
                expected_updated_at,
            )
            .await
    }

    pub async fn list_artifacts(&self, workspace_id: String) -> Result<Vec<ArtifactSummary>> {
        self.storage.list_artifacts(&workspace_id).await
    }

    pub async fn get_artifact(&self, artifact_id: String) -> Result<ArtifactDetail> {
        let mut detail = self.storage.get_artifact(&artifact_id).await?;
        if detail.summary.artifact_type != ArtifactType::CodeFile && is_document(Path::new(&detail.summary.path)) {
            let text = match stored_document_text(&detail) {
                Some(text) => text,
                None => {
                    // Not indexed yet (or changed since): read it once, off the async threads.
                    let bytes = self.storage.read_artifact_blob(&detail.summary.id).await?;
                    let path = detail.summary.path.clone();
                    tokio::task::spawn_blocking(move || extract_document_text(Path::new(&path), &bytes).ok().flatten())
                        .await
                        .context("the document reading task failed")?
                }
            }
            // An unreadable document still opens; it just has no text preview.
            .filter(|value| !value.trim().is_empty());
            detail.content_truncated = text.as_ref().is_some_and(|value| value.len() > DOCUMENT_PREVIEW_CHARS);
            detail.content_preview = text.map(|value| value.chars().take(DOCUMENT_PREVIEW_CHARS).collect());
        }
        Ok(detail)
    }

    /// The stored original of an artifact, for download or opening in its app.
    pub async fn read_artifact_file(&self, artifact_id: &str) -> Result<(ArtifactSummary, Vec<u8>)> {
        let summary = self.storage.get_artifact_summary(artifact_id).await?;
        let bytes = self.storage.read_artifact_blob(artifact_id).await?;
        Ok((summary, bytes))
    }

    /// A reading preview of a business document (Word, Excel, PowerPoint, PDF,
    /// OneNote or Outlook message).
    ///
    /// The preview is kept by content (V0.11.124), so the same document opened again, by anyone, starts no reader. A
    /// reader ends when the request that wanted it goes away.
    pub async fn document_preview(&self, artifact_id: &str) -> Result<DocumentPreview> {
        let summary = self.storage.get_artifact_summary(artifact_id).await?;
        let data_dir = self.storage.data_dir().to_path_buf();
        if let Some(kept) = preview_cache::cached_preview(&data_dir, &summary.content_hash, &summary.path) {
            return Ok(kept);
        }
        let bytes = self.storage.read_artifact_blob(artifact_id).await?;
        let path = summary.path.clone();
        let stop = Arc::new(AtomicBool::new(false));
        let _stop_when_dropped = StopOnDrop(stop.clone());
        let preview = tokio::task::spawn_blocking(move || {
            repomemo_ingestion::with_reader_cancel(stop, || document_preview(Path::new(&path), &bytes))
        })
        .await
        .context("the document preview task failed")?;
        preview_cache::keep_preview(&data_dir, &summary.content_hash, &summary.path, &preview);
        Ok(preview)
    }

    pub async fn update_artifact_title(&self, artifact_id: String, title: String) -> Result<ArtifactSummary> {
        self.storage.update_artifact_title(&artifact_id, &title).await
    }

    pub async fn delete_artifact(&self, artifact_id: String) -> Result<()> {
        self.storage.delete_artifact(&artifact_id).await
    }

    /// Deletes a file and keeps an uploaded one in trash under `deleted_by`'s name (V0.6.15).
    pub async fn delete_artifact_by(&self, artifact_id: String, deleted_by: &str) -> Result<()> {
        self.storage.delete_artifact_by(&artifact_id, Some(deleted_by)).await
    }

    pub async fn index_artifact(&self, artifact_id: String) -> Result<IndexingJobStatus> {
        let pending = self.begin_index_artifact(artifact_id).await?;
        self.finish_index_artifact(pending).await
    }

    /// The first half of indexing one artifact: checks it, and records a
    /// running job so a caller can hand it back before the work is done.
    pub async fn begin_index_artifact(&self, artifact_id: String) -> Result<PendingArtifactIndex> {
        if artifact_id.trim().is_empty() {
            repomemo_domain::bail_invalid!("Artifact id is required.");
        }

        let summary = self.storage.get_artifact_summary(&artifact_id).await?;
        let stage = if matches!(summary.artifact_type, ArtifactType::Image) {
            "analyzing_image"
        } else {
            "extracting_text"
        };
        let mut job = self
            .storage
            .create_indexing_job(&summary.workspace_id, Some(&summary.source_id), stage, Some(1))
            .await?;
        self.storage.set_job_artifact(&job.id, &summary.id).await?;
        job.artifact_id = Some(summary.id.clone());
        Ok(PendingArtifactIndex { job, summary })
    }

    /// The second half: does the work and closes the job, completed or failed.
    pub async fn finish_index_artifact(&self, pending: PendingArtifactIndex) -> Result<IndexingJobStatus> {
        let PendingArtifactIndex { job, summary } = pending;
        match self.index_artifact_inner(&summary).await {
            Ok(result) => {
                let _ = self.storage.clear_index_failure(&summary.id).await;
                self.storage
                    .update_indexing_job(&job.id, "completed", &result.stage, 1, None)
                    .await
            }
            Err(error) => {
                let _ = self
                    .storage
                    .update_indexing_job(&job.id, "failed", "failed", 0, Some(&format!("{error:#}")))
                    .await;
                Err(error)
            }
        }
    }

    pub async fn index_workspace(&self, workspace_id: String) -> Result<IndexingJobStatus> {
        let pending = self.begin_index_workspace(workspace_id).await?;
        self.finish_index_workspace(pending).await
    }

    /// Queues the files that `patterns` leave out, or bring back, compared with the rules in force (V0.14.141).
    pub async fn requeue_for_exclusions(&self, workspace_id: &str, patterns: &[String]) -> Result<usize> {
        let before = self.storage.index_exclusions(workspace_id).await?;
        let changed = self
            .storage
            .list_artifacts(workspace_id)
            .await?
            .into_iter()
            .filter(|artifact| excluded(&before, &artifact.path) != excluded(patterns, &artifact.path))
            .map(|artifact| artifact.id)
            .collect::<Vec<_>>();
        self.storage.requeue_artifacts(&changed).await?;
        Ok(changed.len())
    }

    /// Files an indexer upgrade would read the same are marked current and not read again (V0.14.142).
    pub(crate) async fn keep_current_readings(&self) -> Result<()> {
        let kept = self
            .storage
            .outdated_readings(INDEXER_VERSION)
            .await?
            .into_iter()
            .filter(|(_, path, version)| !repomemo_indexer::reading_changed(*version, path))
            .map(|(id, ..)| id)
            .collect::<Vec<_>>();
        if !kept.is_empty() {
            self.storage.keep_readings(&kept, INDEXER_VERSION).await?;
        }
        Ok(())
    }

    /// The first half of re-indexing a workspace: finds what is stale and
    /// records a running job whose total is that number.
    pub async fn begin_index_workspace(&self, workspace_id: String) -> Result<PendingWorkspaceIndex> {
        if workspace_id.trim().is_empty() {
            repomemo_domain::bail_invalid!("Workspace id is required.");
        }

        if !self.storage.workspace_exists(&workspace_id).await? {
            repomemo_domain::bail_not_found!("Workspace was not found.");
        }

        // Incremental: artifacts already indexed by the current indexer are left alone.
        self.keep_current_readings().await?;
        let artifacts = self
            .storage
            .list_artifacts_needing_index(Some(&workspace_id), INDEXER_VERSION, true)
            .await?;
        let total = artifacts.len() as i64;
        let job = self
            .storage
            .create_job(&workspace_id, None, "indexing", "chunking_workspace", Some(total))
            .await?;
        Ok(PendingWorkspaceIndex { job, artifacts })
    }

    /// The second half: indexes one artifact after another, honouring a
    /// cancel request between them, and closes the job.
    pub async fn finish_index_workspace(&self, pending: PendingWorkspaceIndex) -> Result<IndexingJobStatus> {
        let PendingWorkspaceIndex { job, artifacts } = pending;
        let mut indexed = 0_i64;
        for artifact in artifacts {
            if self.storage.is_job_cancel_requested(&job.id).await? {
                return self
                    .storage
                    .update_indexing_job(&job.id, "cancelled", "cancelled", indexed, None)
                    .await;
            }

            if let Err(error) = self.index_artifact_inner(&artifact).await {
                let _ = self
                    .storage
                    .update_indexing_job(
                        &job.id,
                        "failed",
                        "failed",
                        indexed,
                        Some(&format!("{}: {error}", artifact.path)),
                    )
                    .await;
                return Err(error);
            }

            indexed += 1;
            let _ = self
                .storage
                .update_indexing_job(&job.id, "running", "chunking_workspace", indexed, None)
                .await?;
        }

        self.storage
            .update_indexing_job(&job.id, "completed", "chunked_workspace", indexed, None)
            .await
    }

    /// Artifacts that were never indexed, or were indexed by an older indexer
    /// version, across every workspace. Images are only listed until their
    /// first index, so refreshing never repeats vision analysis. Repository
    /// files are left to their repository's sync.
    pub async fn artifacts_needing_index(&self) -> Result<Vec<ArtifactSummary>> {
        self.keep_current_readings().await?;
        self.storage
            .list_artifacts_needing_index(None, INDEXER_VERSION, false)
            .await
    }

    pub async fn workspace_overview(&self, workspace_id: String) -> Result<WorkspaceOverview> {
        self.storage.workspace_overview(&workspace_id).await
    }

    pub async fn create_memory_card(&self, request: CreateMemoryCardRequest) -> Result<MemoryCard> {
        validate_memory_card_fields(&request.title, &request.body_markdown, &request.source)?;
        if !self.storage.workspace_exists(&request.workspace_id).await? {
            repomemo_domain::bail_not_found!("Workspace was not found.");
        }
        self.storage
            .create_memory_card_by(
                &request.workspace_id,
                &request.title,
                &request.body_markdown,
                &request.source,
                request.confidence,
                &request.citations,
                request.author_user_id.as_deref(),
            )
            .await
    }

    pub async fn update_memory_card(&self, request: UpdateMemoryCardRequest) -> Result<MemoryCard> {
        validate_memory_card_fields(&request.title, &request.body_markdown, &request.source)?;
        self.storage
            .update_memory_card_by(
                &request.card_id,
                &request.title,
                &request.body_markdown,
                &request.source,
                request.confidence,
                request.citations.as_deref(),
                request.expected_revision,
                request.author_user_id.as_deref(),
            )
            .await
    }

    pub async fn delete_memory_card(&self, card_id: String) -> Result<()> {
        if card_id.trim().is_empty() {
            repomemo_domain::bail_invalid!("Memory card id is required.");
        }
        self.storage.delete_memory_card(&card_id).await
    }

    /// Deletes a card and keeps it in trash with its history under `deleted_by`'s name (V0.6.15).
    pub async fn delete_memory_card_by(&self, card_id: String, deleted_by: &str) -> Result<()> {
        if card_id.trim().is_empty() {
            repomemo_domain::bail_invalid!("Memory card id is required.");
        }
        self.storage.delete_memory_card_by(&card_id, Some(deleted_by)).await
    }

    pub async fn list_memory_cards(&self, workspace_id: String) -> Result<Vec<MemoryCardSummary>> {
        if workspace_id.trim().is_empty() {
            repomemo_domain::bail_invalid!("Workspace id is required.");
        }
        self.storage.list_memory_cards(&workspace_id).await
    }

    pub async fn search_memory_cards(&self, workspace_id: String, query: String) -> Result<Vec<MemoryCardSummary>> {
        if workspace_id.trim().is_empty() {
            repomemo_domain::bail_invalid!("Workspace id is required.");
        }
        self.storage.search_memory_cards(&workspace_id, &query).await
    }

    pub async fn get_memory_card(&self, card_id: String) -> Result<MemoryCardDetail> {
        if card_id.trim().is_empty() {
            repomemo_domain::bail_invalid!("Memory card id is required.");
        }
        self.storage.get_memory_card(&card_id).await
    }

    pub async fn export_memory_card(&self, card_id: String) -> Result<String> {
        let detail = self.get_memory_card(card_id.clone()).await?;
        // What each citation pointed at when the newest revision was saved, so the export cannot read as current
        // after a source changed (V0.6.10).
        let newest = self.storage.newest_memory_revision(&card_id).await?;
        let newest = newest.as_ref();
        let mut markdown = format!(
            "# {}\n\n{}\n\n## Record\n\n- Source: {}\n- Updated: {}\n- Revision: {}\n\n## Evidence\n",
            detail.card.title,
            detail.card.body_markdown.trim(),
            detail.card.source,
            detail.card.updated_at,
            newest.map_or_else(|| "not recorded".to_owned(), |found| found.revision.to_string()),
        );
        if detail.evidence.is_empty() {
            markdown.push_str("\n_No linked evidence._\n");
        } else {
            for evidence in detail.evidence {
                if evidence.exists {
                    let location = match (evidence.start_line, evidence.end_line) {
                        (Some(start), Some(end)) if start != end => format!("lines {start}-{end}"),
                        (Some(line), _) => format!("line {line}"),
                        _ => evidence
                            .heading_path
                            .map(|heading| format!("section {heading}"))
                            .unwrap_or_else(|| "whole artifact".to_owned()),
                    };
                    let artifact = evidence
                        .artifact_id
                        .clone()
                        .unwrap_or_else(|| evidence.target_id.clone());
                    let recorded = newest.and_then(|found| {
                        found
                            .citations
                            .iter()
                            .find(|citation| citation.target_id == evidence.target_id)
                            .map(|citation| citation.content_hash.clone())
                    });
                    let now = self
                        .storage
                        .get_artifact_summary(&artifact)
                        .await
                        .ok()
                        .map(|summary| summary.content_hash);
                    let short = |hash: &str| hash[..hash.len().min(12)].to_owned();
                    let binding = match (recorded.as_deref(), now.as_deref()) {
                        (Some(recorded), Some(now)) if !recorded.is_empty() && recorded == now => {
                            format!("content `{}` as cited", short(recorded))
                        }
                        (Some(recorded), Some(now)) if !recorded.is_empty() => {
                            format!(
                                "SOURCE CHANGED since cited: cited content `{}`, now `{}`",
                                short(recorded),
                                short(now)
                            )
                        }
                        _ => "cited content not recorded".to_owned(),
                    };
                    markdown.push_str(&format!(
                        "\n- [{}]({}) — artifact `{}`; source `{}`; {}; review: {}; {}\n",
                        evidence.title.unwrap_or_else(|| "Untitled evidence".to_owned()),
                        evidence.path.unwrap_or_else(|| evidence.target_id.clone()),
                        artifact,
                        evidence.source_id.unwrap_or_else(|| "unavailable".to_owned()),
                        location,
                        evidence.review_status.unwrap_or_else(|| "active".to_owned()),
                        binding,
                    ));
                } else {
                    markdown.push_str(&format!(
                        "\n- MISSING SOURCE — {} `{}`; the linked source is no longer available.\n",
                        evidence.target_type, evidence.target_id
                    ));
                }
            }
        }
        Ok(markdown)
    }

    /// Keyword search, plus passages found by meaning when the workspace has
    /// an embedding provider. A provider failure falls back to keywords so
    /// search keeps working when the embedding model is unreachable.
    pub async fn search_workspace(&self, request: SearchRequest) -> Result<Vec<SearchResult>> {
        Ok(self.search_workspace_detailed(request, true).await?.0)
    }

    /// [`RepoMemoCore::search_workspace`] for a model: when fewer than three passages carry every word of the query, the passages
    /// that carry any meaningful word follow, so a question written as search terms does not come back empty.
    pub async fn search_workspace_broadening(&self, request: SearchRequest) -> Result<Vec<SearchResult>> {
        if request.query.trim().is_empty() {
            return Ok(Vec::new());
        }
        let embedding = self
            .query_embedding(&request.workspace_id, None, &request.query)
            .await
            .unwrap_or(None);
        let profile = self.ranking_profile(&request.workspace_id).await;
        let (results, _) = self
            .ranked_search(
                request,
                KeywordMode::AllTermsThenAny,
                embedding
                    .as_ref()
                    .map(|(model, vector)| (model.as_str(), vector.as_slice())),
                &profile,
            )
            .await?;
        Ok(results)
    }

    /// Search as every reader of it does: found and ranked, then put in the order of the reranking model where there is one.
    async fn ranked_search(
        &self,
        request: SearchRequest,
        mode: KeywordMode,
        query_embedding: Option<(&str, &[f32])>,
        profile: &RankingProfile,
    ) -> Result<(Vec<SearchResult>, bool)> {
        if self.reranker.is_none() {
            return self
                .retrieval
                .hybrid_search(request, mode, query_embedding, profile)
                .await;
        }
        let wanted = request.limit.unwrap_or(12).clamp(1, 100) as usize;
        let deeper = SearchRequest {
            limit: Some(wanted.max(rerank::READ) as i64),
            ..request.clone()
        };
        let (mut results, by_meaning) = self
            .retrieval
            .hybrid_search(deeper, mode, query_embedding, profile)
            .await?;
        self.rerank(&repomemo_retrieval::said(&request.query), &mut results)
            .await;
        results.truncate(wanted);
        Ok((results, by_meaning))
    }

    /// Runs the test questions of a workspace as the search page would, and keeps where each found its file (V0.14.7).
    pub async fn run_search_checks(&self, workspace_id: &str) -> Result<()> {
        let checks = self.storage().list_search_checks(workspace_id).await?;
        let search = |query: &String| SearchRequest {
            workspace_id: workspace_id.to_owned(),
            query: query.clone(),
            limit: Some(20),
            ..Default::default()
        };
        let searches = checks.iter().map(|check| (search(&check.query), true)).collect();
        let mut places = Vec::new();
        for (check, found) in checks.iter().zip(self.search_workspaces_detailed(searches, 4).await) {
            let mut files: Vec<String> = Vec::new();
            for hit in found?.0 {
                if !files.contains(&hit.artifact_id) {
                    files.push(hit.artifact_id);
                }
            }
            let place = files.iter().position(|file| *file == check.artifact_id);
            places.push((check.id.clone(), place.map_or(0, |place| place as i64 + 1)));
        }
        self.storage().record_search_places(&places).await
    }

    /// Search, saying whether the query was also matched by meaning. With
    /// `by_meaning` false the query is never sent to the workspace's embedding
    /// provider: the search is by keywords only. A search across workspaces
    /// uses this for those where the AI policy keeps AI from the caller.
    pub async fn search_workspace_detailed(
        &self,
        request: SearchRequest,
        by_meaning: bool,
    ) -> Result<(Vec<SearchResult>, bool)> {
        if request.query.trim().is_empty() {
            return Ok((Vec::new(), false));
        }
        let embedding = if by_meaning {
            self.query_embedding(&request.workspace_id, None, &request.query)
                .await
                .unwrap_or(None)
        } else {
            None
        };
        self.search_with_embedding(request, embedding).await
    }

    /// [`RepoMemoCore::search_workspace_detailed`] for the search page, with what was looked for when that is not what was typed. `exact`
    /// corrects nothing.
    pub async fn search_workspace_as_meant(
        &self,
        mut request: SearchRequest,
        exact: bool,
    ) -> Result<(Vec<SearchResult>, bool, Option<String>)> {
        if request.query.trim().is_empty() {
            return Ok((Vec::new(), false, None));
        }
        let embedding = self
            .query_embedding(&request.workspace_id, None, &request.query)
            .await
            .unwrap_or(None);
        let meant = self
            .retrieval
            .rarest_words(&request.workspace_id, &request.query)
            .await?;
        if let Some(rarest) = &meant {
            request.query = rarest.clone();
        }
        let found = self.search_with_embedding(request.clone(), embedding.clone()).await?;
        // Nothing holds the words as they were typed: the nearest ones are tried (V0.14.90).
        if !exact && found.0.iter().all(|hit| hit.match_kind == "semantic") {
            if let Some(corrected) = self.retrieval.corrected(&request.workspace_id, &request.query).await? {
                request.query = corrected.clone();
                let nearest = self.search_with_embedding(request, embedding).await?;
                if !nearest.0.is_empty() {
                    return Ok((nearest.0, nearest.1, Some(corrected)));
                }
            }
        }
        Ok((found.0, found.1, meant))
    }

    /// How a query is read in a workspace (V0.14.100).
    pub async fn search_reading(&self, workspace_id: &str, query: &str) -> Result<repomemo_domain::SearchReading> {
        self.retrieval.reading(workspace_id, query).await
    }

    /// How many files each file type, language and source would give for this search (V0.14.122).
    pub async fn search_counts(&self, request: SearchRequest) -> Result<repomemo_domain::SearchCounts> {
        let (types, languages, sources) = (
            request.artifact_types.clone(),
            request.languages.clone(),
            request.source_ids.clone(),
        );
        // shortcut: counted among the best 100 files, by words; an exact count needs a faceted query of its own.
        let found = self
            .retrieval
            .search(SearchRequest {
                artifact_types: Vec::new(),
                languages: Vec::new(),
                source_ids: Vec::new(),
                limit: Some(100),
                ..request.clone()
            })
            .await?;
        // A result carries its source's name: the chosen sources are known by the names of what they alone give.
        let chosen_sources: Option<std::collections::HashSet<String>> = if sources.is_empty() {
            None
        } else {
            let alone = SearchRequest {
                artifact_types: Vec::new(),
                languages: Vec::new(),
                limit: Some(100),
                ..request
            };
            Some(
                self.retrieval
                    .search(alone)
                    .await?
                    .into_iter()
                    .map(|hit| hit.source_name)
                    .collect(),
            )
        };
        let mut counts = repomemo_domain::SearchCounts::default();
        for hit in found {
            let kind = serde_json::to_value(&hit.artifact_type)?
                .as_str()
                .unwrap_or_default()
                .to_owned();
            let language = hit.language.clone().unwrap_or_default();
            let of_type = types.is_empty() || types.contains(&hit.artifact_type);
            let of_language = languages.is_empty() || languages.iter().any(|one| one.eq_ignore_ascii_case(&language));
            let of_source = chosen_sources
                .as_ref()
                .is_none_or(|names| names.contains(&hit.source_name));
            if of_language && of_source {
                *counts.types.entry(kind).or_default() += 1;
            }
            if of_type && of_source && !language.is_empty() {
                *counts.languages.entry(language).or_default() += 1;
            }
            if of_type && of_language {
                *counts.sources.entry(hit.source_name).or_default() += 1;
            }
        }
        Ok(counts)
    }

    /// Which filter or word alone keeps a search from finding anything (V0.14.92).
    pub async fn search_obstacles(&self, request: SearchRequest) -> Result<repomemo_domain::SearchObstacles> {
        let request = SearchRequest {
            limit: Some(1),
            ..request
        };
        type Clear = fn(&mut SearchRequest);
        let filters: [(&str, Clear); 13] = [
            ("type", |request| request.artifact_types.clear()),
            ("lang", |request| request.languages.clear()),
            ("from", |request| request.source_ids.clear()),
            ("in", |request| request.folder_id = None),
            ("is", |request| {
                let every = ["active", "needs_review", "verified", "outdated", "superseded"];
                request.lifecycle_statuses = every.map(str::to_owned).to_vec();
            }),
            ("after", |request| request.modified_after = None),
            ("before", |request| request.modified_before = None),
            ("by", |request| request.author = None),
            ("label", |request| request.label_id = None),
            ("name", |request| request.name = None),
            ("has", |request| request.has = None),
            ("written-after", |request| request.document_after = None),
            ("written-before", |request| request.document_before = None),
        ];
        let mut obstacles = repomemo_domain::SearchObstacles::default();
        let as_asked = serde_json::to_value(&request)?;
        for (name, clear) in filters {
            let mut without = request.clone();
            clear(&mut without);
            if serde_json::to_value(&without)? != as_asked && !self.retrieval.search(without).await?.is_empty() {
                obstacles.filters.push(name.to_owned());
            }
        }
        let words: Vec<&str> = request.query.split_whitespace().take(12).collect();
        for at in 0..words.len() {
            if words.len() < 2 || request.query.contains(['"', '(', '“', '«']) {
                break;
            }
            let mut rest = words.clone();
            rest.remove(at);
            let without = SearchRequest {
                query: rest.join(" "),
                ..request.clone()
            };
            if !self.retrieval.search(without).await?.is_empty() {
                obstacles.words.push(words[at].to_owned());
            }
        }
        Ok(obstacles)
    }

    async fn search_with_embedding(
        &self,
        request: SearchRequest,
        embedding: Option<(String, Vec<f32>)>,
    ) -> Result<(Vec<SearchResult>, bool)> {
        let profile = self.ranking_profile(&request.workspace_id).await;
        let (results, _) = self
            .ranked_search(
                request,
                KeywordMode::AllTerms,
                embedding
                    .as_ref()
                    .map(|(model, vector)| (model.as_str(), vector.as_slice())),
                &profile,
            )
            .await?;
        Ok((results, embedding.is_some()))
    }

    /// [`RepoMemoCore::search_workspace_detailed`] for several workspaces at once, `concurrency` of
    /// them at a time. Each input is a search and whether it may be by meaning; the answers come back
    /// in the order of the inputs. A query that is searched by meaning is embedded once for each
    /// provider (the same kind, address and model, and key) the workspaces use, not once for each
    /// workspace; a provider that fails leaves its workspaces on keywords.
    pub async fn search_workspaces_detailed(
        &self,
        inputs: Vec<(SearchRequest, bool)>,
        concurrency: usize,
    ) -> Vec<Result<(Vec<SearchResult>, bool)>> {
        let mut shared_embeddings: std::collections::HashMap<String, Option<(String, Vec<f32>)>> =
            std::collections::HashMap::new();
        let mut keys: Vec<Option<String>> = Vec::with_capacity(inputs.len());
        for (request, by_meaning) in &inputs {
            let mut key = None;
            if *by_meaning && !request.query.trim().is_empty() {
                if let Ok(Some(mut settings)) = self.embedding_provider_for_workspace(&request.workspace_id).await {
                    if let Ok(model) = self.searching_model(&request.workspace_id, &settings).await {
                        settings.embedding_model = Some(model);
                    }
                    // A spent organization budget leaves the search to keywords (V0.11.82).
                    if !self
                        .organization_budget_allows(&request.workspace_id, &settings)
                        .await
                        .unwrap_or(true)
                    {
                        keys.push(None);
                        continue;
                    }
                    let shared = format!(
                        "{}\u{1f}{}\u{1f}{}\u{1f}{}\u{1f}{}",
                        settings.provider_type,
                        settings.base_url.as_deref().unwrap_or_default(),
                        settings.embedding_model_name(),
                        settings.api_key.as_deref().unwrap_or_default(),
                        request.query
                    );
                    if !shared_embeddings.contains_key(&shared) {
                        let model = settings.embedding_model_name().to_owned();
                        let embedded = match provider_from_settings(settings) {
                            Ok(provider) => provider
                                .embed(vec![repomemo_retrieval::said(&request.query)], json!({ "query": true }))
                                .await
                                .ok()
                                .and_then(|vectors| vectors.into_iter().next())
                                .filter(|vector| !vector.is_empty())
                                .map(|vector| (model, vector)),
                            Err(_) => None,
                        };
                        let _ = self
                            .storage
                            .record_ai_tokens(
                                &request.workspace_id,
                                "embedding",
                                embeddings::estimated_tokens(request.query.chars().count()),
                            )
                            .await;
                        shared_embeddings.insert(shared.clone(), embedded);
                    }
                    key = Some(shared);
                }
            }
            keys.push(key);
        }
        let count = inputs.len();
        let gate = std::sync::Arc::new(tokio::sync::Semaphore::new(concurrency.max(1)));
        let mut running = tokio::task::JoinSet::new();
        for (index, (request, _)) in inputs.into_iter().enumerate() {
            let embedding = keys[index]
                .as_ref()
                .and_then(|key| shared_embeddings.get(key).cloned().flatten());
            let core = self.clone();
            let gate = gate.clone();
            running.spawn(async move {
                let _turn = gate.acquire_owned().await;
                let outcome = if request.query.trim().is_empty() {
                    Ok((Vec::new(), false))
                } else {
                    core.search_with_embedding(request, embedding).await
                };
                (index, outcome)
            });
        }
        type Outcome = Result<(Vec<SearchResult>, bool)>;
        let mut outcomes: Vec<Option<Outcome>> = (0..count).map(|_| None).collect();
        while let Some(finished) = running.join_next().await {
            if let Ok((index, outcome)) = finished {
                outcomes[index] = Some(outcome);
            }
        }
        outcomes
            .into_iter()
            .map(|outcome| outcome.unwrap_or_else(|| Err(anyhow::anyhow!("the search of a workspace did not finish"))))
            .collect()
    }

    pub async fn list_symbols(&self, artifact_id: String) -> Result<Vec<Symbol>> {
        if artifact_id.trim().is_empty() {
            repomemo_domain::bail_invalid!("Artifact id is required.");
        }
        self.storage.list_symbols(&artifact_id).await
    }

    pub async fn search_symbols(&self, workspace_id: String, query: String) -> Result<Vec<SymbolSearchResult>> {
        if workspace_id.trim().is_empty() {
            repomemo_domain::bail_invalid!("Workspace id is required.");
        }
        self.storage.search_symbols(&workspace_id, &query, 30).await
    }

    pub async fn list_provider_settings(&self, workspace_id: String) -> Result<Vec<ProviderSettings>> {
        if workspace_id.trim().is_empty() {
            repomemo_domain::bail_invalid!("Workspace id is required.");
        }
        self.storage.list_provider_settings(&workspace_id).await
    }

    pub async fn save_provider_settings(&self, settings: ProviderSettings) -> Result<ProviderSettings> {
        let workspace_id = settings
            .workspace_id
            .as_deref()
            .context("Provider settings must belong to a workspace.")?;
        if !self.storage.workspace_exists(workspace_id).await? {
            repomemo_domain::bail_not_found!("Workspace was not found.");
        }
        validate_settings(&settings)?;
        self.storage.save_provider_settings(settings).await
    }

    pub async fn test_provider(&self, provider_id: String) -> Result<ProviderTestResult> {
        let settings = self.storage.get_provider_settings(&provider_id).await?;
        if settings.purpose() == "embedding" {
            // An embedding model cannot chat, so test what it is used for.
            let model = settings.embedding_model_name().to_owned();
            let provider = provider_from_settings(settings)?;
            let (success, message) = match provider
                .embed(vec!["RepoMemo connection test".to_owned()], json!({}))
                .await
            {
                Ok(vectors) => (
                    true,
                    format!(
                    "Embeddings work with {model} ({} dimensions). Indexed passages are embedded in the background.",
                    vectors.first().map_or(0, Vec::len)
                ),
                ),
                Err(error) => (false, format!("{error:#}")),
            };
            return Ok(ProviderTestResult {
                provider_id,
                success,
                message,
            });
        }
        let manual_traits = settings.metadata.get("traits_manual").and_then(Value::as_bool) == Some(true);
        let text_settings = (settings.purpose() == "text").then(|| settings.clone());
        let provider = provider_from_settings(settings)?;
        let mut result = provider.test_connection().await?;
        if let (true, Some(mut saved)) = (result.success, text_settings) {
            if manual_traits {
                let traits = ModelTraits::from_metadata(&saved.metadata);
                result.message = format!(
                    "{} Tools: {} and a context of {} tokens, as set by an administrator.",
                    result.message,
                    traits.tool_mode.as_str(),
                    traits.context_tokens
                );
            } else {
                let traits = detect_model_traits(&provider).await;
                traits.write_to(&mut saved.metadata);
                self.storage.save_provider_settings(saved).await?;
                result.message = format!(
                    "{} Tools: {} and a context of {} tokens.",
                    result.message,
                    traits.tool_mode.as_str(),
                    traits.context_tokens
                );
            }
        }
        Ok(result)
    }

    pub async fn summarize_artifact(&self, artifact_id: String, provider_id: String) -> Result<SummaryResult> {
        let detail = self.storage.get_artifact(&artifact_id).await?;
        if detail.chunks.is_empty() {
            repomemo_domain::bail_invalid!(
                "Index this artifact before requesting a summary so RepoMemo can cite its content."
            );
        }
        let settings = self.storage.get_provider_settings(&provider_id).await?;
        if !settings.enabled {
            repomemo_domain::bail_invalid!("Enable this local provider before using AI. No content was sent.");
        }
        if settings.workspace_id.as_deref() != Some(detail.summary.workspace_id.as_str()) {
            repomemo_domain::bail_invalid!("The selected provider belongs to a different workspace.");
        }
        let kept = self.kept_here(&detail.summary.workspace_id, &settings).await?;
        if kept.contains(&detail.summary.id) {
            repomemo_domain::bail_invalid!("This file is in a folder closed to CAIRN, so its text does not go to a cloud model. No content was sent.");
        }
        let provider = provider_from_settings(settings)?;
        let title = detail.summary.title.clone();
        let sections = detail
            .chunks
            .iter()
            .map(
                |chunk| match chunk.heading_path.as_deref().filter(|heading| !heading.is_empty()) {
                    Some(heading) => format!("{heading}\n{}", chunk.text),
                    None => chunk.text.clone(),
                },
            )
            .collect::<Vec<_>>();
        let total_chars = sections.iter().map(|section| section.chars().count()).sum::<usize>();
        let mut warnings = vec![
            "Generated by the configured AI provider. Verify cited source text before relying on the summary."
                .to_owned(),
        ];
        let system = format!("{} You summarize technical documents faithfully for engineers. Use only the supplied text, keep names, numbers and decisions exact, and never add facts.", agent::cairn_persona());

        let (summary_markdown, used) = if total_chars <= SUMMARY_SINGLE_PASS_CHARS {
            let summary = provider
                .generate(GenerateRequest {
                    system: Some(system),
                    prompt: format!("Summarize '{title}'. Open with one sentence on what it is, then the key points as a short list. Be concise."),
                    context: sections.join("\n\n"),
                    options: json!({ "temperature": 0.2 }),
                })
                .await?;
            (summary, (0..sections.len()).collect::<Vec<_>>())
        } else {
            // Too long for one request: take notes on each part, then write
            // the summary from the notes.
            let mut parts = group_sections(&sections, SUMMARY_PART_CHARS);
            if parts.len() > SUMMARY_MAX_PARTS {
                let all = parts.len();
                parts = evenly_spaced(parts, SUMMARY_MAX_PARTS);
                warnings.push(format!("This file is long, so the summary is based on {SUMMARY_MAX_PARTS} of its {all} parts, spread evenly through it."));
            }
            let mut notes = Vec::with_capacity(parts.len());
            for (number, part) in parts.iter().enumerate() {
                let context = part
                    .iter()
                    .map(|&index| sections[index].chars().take(SUMMARY_PART_CHARS).collect::<String>())
                    .collect::<Vec<_>>()
                    .join("\n\n");
                let note = provider
                    .generate(GenerateRequest {
                        system: Some(system.clone()),
                        prompt: format!("This is part {} of {} of '{title}'. List its key points as short bullets: purpose, behaviour, decisions, names and numbers.", number + 1, parts.len()),
                        context,
                        options: json!({ "temperature": 0.1 }),
                    })
                    .await?;
                notes.push(format!("Part {}:\n{note}", number + 1));
            }
            let summary = provider
                .generate(GenerateRequest {
                    system: Some(system),
                    prompt: format!("These are notes on consecutive parts of '{title}'. Write one concise summary of the whole file: one sentence on what it is, then the key points as a short list. Merge repeated points."),
                    context: notes.join("\n\n"),
                    options: json!({ "temperature": 0.2 }),
                })
                .await?;
            (summary, parts.into_iter().flatten().collect())
        };
        let citations = used
            .into_iter()
            .map(|index| &detail.chunks[index])
            .map(|chunk| repomemo_domain::Citation {
                locator: None,
                artifact_id: detail.summary.id.clone(),
                chunk_id: Some(chunk.id.clone()),
                title: detail.summary.title.clone(),
                path: detail.summary.path.clone(),
                start_line: chunk.start_line,
                end_line: chunk.end_line,
                confidence: None,
                commit: None,
                last_author: metadata_text(&detail.metadata, "last_author"),
                last_changed_at: metadata_text(&detail.metadata, "last_changed_at"),
            })
            .collect();
        Ok(SummaryResult {
            summary_markdown,
            citations,
            warnings,
        })
    }

    /// The first passages of a file, as what a description of the whole of it is checked against.
    pub(crate) async fn whole_file_citations(&self, artifact_id: &str) -> Result<Vec<repomemo_domain::Citation>> {
        const FIRST: usize = 5;
        let file = self.storage.get_artifact_summary(artifact_id).await?;
        let chunks = self.storage.list_chunks_for_artifact(artifact_id).await?;
        let citation = |chunk: repomemo_domain::Chunk| repomemo_domain::Citation {
            artifact_id: file.id.clone(),
            chunk_id: Some(chunk.id),
            title: file.title.clone(),
            path: file.path.clone(),
            start_line: chunk.start_line,
            end_line: chunk.end_line,
            confidence: None,
            commit: None,
            last_author: None,
            last_changed_at: None,
            locator: None,
        };
        Ok(chunks.into_iter().take(FIRST).map(citation).collect())
    }

    pub async fn summarize_workspace(&self, workspace_id: String, provider_id: String) -> Result<SummaryResult> {
        let settings = self.storage.get_provider_settings(&provider_id).await?;
        if !settings.enabled {
            repomemo_domain::bail_invalid!("Enable this provider before using AI. No content was sent.");
        }
        if settings.workspace_id.as_deref() != Some(workspace_id.as_str()) {
            repomemo_domain::bail_invalid!("The selected provider belongs to a different workspace.");
        }
        let kept = self.kept_here(&workspace_id, &settings).await?;
        let mut artifacts = self.storage.list_artifacts(&workspace_id).await?;
        artifacts.retain(|artifact| !kept.contains(&artifact.id));
        let mut context_sections = Vec::new();
        let mut citations = Vec::new();
        let mut used_chars = 0_usize;
        for artifact in artifacts {
            if used_chars >= 18_000 || context_sections.len() >= 30 {
                break;
            }
            let detail = self.storage.get_artifact(&artifact.id).await?;
            for chunk in detail.chunks.into_iter().take(2) {
                if used_chars >= 18_000 || context_sections.len() >= 30 {
                    break;
                }
                let text = chunk.text.chars().take(1_200).collect::<String>();
                used_chars += text.len();
                context_sections.push(format!(
                    "[{}] {} ({})\n{}",
                    chunk.id, detail.summary.title, detail.summary.path, text
                ));
                citations.push(repomemo_domain::Citation {
                    locator: None,
                    artifact_id: detail.summary.id.clone(),
                    chunk_id: Some(chunk.id),
                    title: detail.summary.title.clone(),
                    path: detail.summary.path.clone(),
                    start_line: chunk.start_line,
                    end_line: chunk.end_line,
                    confidence: None,
                    commit: None,
                    last_author: metadata_text(&detail.metadata, "last_author"),
                    last_changed_at: metadata_text(&detail.metadata, "last_changed_at"),
                });
            }
        }
        if context_sections.is_empty() {
            repomemo_domain::bail_invalid!(
                "Index at least one artifact before requesting a workspace summary so RepoMemo can cite its content."
            );
        }
        let provider = provider_from_settings(settings)?;
        let summary_markdown = provider.generate(GenerateRequest {
            system: Some(format!("{} You brief engineers joining a project, using only the supplied excerpts from its files. Never add facts that are not in them.", agent::cairn_persona())),
            prompt: "Summarize this workspace for an engineer joining the project. Cover the major components, important behavior, and any notable gaps. Use only the supplied local context.".to_owned(),
            context: context_sections.join("\n\n"),
            options: json!({ "temperature": 0.2 }),
        }).await?;
        Ok(SummaryResult {
            summary_markdown,
            citations,
            warnings: vec![
                "This overview is based on the cited indexed excerpts, not necessarily every file in the workspace."
                    .to_owned(),
            ],
        })
    }

    pub async fn app_settings(&self) -> Result<AppSettings> {
        let (ai_enabled, active_provider) = self.storage.app_ai_status().await?;
        Ok(AppSettings {
            data_dir: self.storage.data_dir().display().to_string(),
            ai_enabled,
            active_provider,
        })
    }

    pub async fn embed_workspace(&self, workspace_id: String, provider_id: String) -> Result<IndexingJobStatus> {
        let settings = self.storage.get_provider_settings(&provider_id).await?;
        if !settings.enabled {
            repomemo_domain::bail_invalid!("Enable this provider before building embeddings.");
        }
        if settings.workspace_id.as_deref() != Some(workspace_id.as_str()) {
            repomemo_domain::bail_invalid!("The selected provider belongs to a different workspace.");
        }
        let kept = self.kept_here(&workspace_id, &settings).await?;
        let mut chunks = self.storage.list_workspace_chunks(&workspace_id).await?;
        chunks.retain(|chunk| !kept.contains(&chunk.artifact_id));
        if chunks.is_empty() {
            repomemo_domain::bail_invalid!("Index artifacts before building embeddings.");
        }
        let job = self
            .storage
            .create_job(
                &workspace_id,
                None,
                "embedding",
                "embedding_workspace",
                Some(chunks.len() as i64),
            )
            .await?;
        let provider = provider_from_settings(settings.clone())?;
        let mut completed = 0_i64;
        for batch in chunks.chunks(16) {
            if self.storage.is_job_cancel_requested(&job.id).await? {
                return self
                    .storage
                    .update_indexing_job(&job.id, "cancelled", "cancelled", completed, None)
                    .await;
            }
            let vectors = provider
                .embed(batch.iter().map(|chunk| chunk.text.clone()).collect(), json!({}))
                .await?;
            if vectors.len() != batch.len() {
                bail!("Provider returned an unexpected embedding count.");
            }
            self.storage
                .upsert_embeddings(
                    &workspace_id,
                    settings
                        .embedding_model
                        .as_deref()
                        .or(settings.model.as_deref())
                        .unwrap_or("unknown"),
                    batch
                        .iter()
                        .zip(vectors)
                        .map(|(chunk, vector)| (chunk.id.clone(), vector))
                        .collect(),
                )
                .await?;
            completed += batch.len() as i64;
            self.storage
                .update_indexing_job(&job.id, "running", "embedding_workspace", completed, None)
                .await?;
        }
        self.storage
            .update_indexing_job(&job.id, "completed", "embedded_workspace", completed, None)
            .await
    }

    pub async fn ask_workspace(&self, request: AskRequest) -> Result<AskAnswer> {
        self.ask_workspace_in_conversation(request, &[]).await
    }

    /// Ask with the earlier turns of a conversation (already fitted to the
    /// token budget). They are searched with, so a follow-up finds what it is
    /// about, and shown to the model only to resolve what "it" and "that file"
    /// mean; the answer still rests on the numbered passages.
    pub async fn ask_workspace_in_conversation(
        &self,
        request: AskRequest,
        history: &[AgentHistoryTurn],
    ) -> Result<AskAnswer> {
        if request.workspace_id.trim().is_empty() || request.question.trim().is_empty() {
            repomemo_domain::bail_invalid!("A workspace and question are required.");
        }
        let provider_id = request
            .provider_id
            .as_deref()
            .context("Enable a provider before using Ask.")?;
        let settings = self.storage.get_provider_settings(provider_id).await?;
        if !settings.enabled {
            repomemo_domain::bail_invalid!("Enable this provider before using Ask. No content was sent.");
        }
        if settings.workspace_id.as_deref() != Some(request.workspace_id.as_str()) {
            repomemo_domain::bail_invalid!("The selected provider belongs to a different workspace.");
        }
        let kept = self.kept_here(&request.workspace_id, &settings).await?;
        let provider = provider_from_settings(settings)?;
        let search_query = agent::follow_up_query(&request.question, history);
        let mut warnings = Vec::new();
        let embedding_settings = self.embedding_provider_for_workspace(&request.workspace_id).await?;
        let semantic_configured = embedding_settings.is_some();
        let query_embedding = match self
            .query_embedding(&request.workspace_id, Some(provider_id), &search_query)
            .await
        {
            Ok(embedding) => embedding,
            Err(error) => {
                warnings.push(format!(
                    "Search by meaning was skipped because the embedding provider failed: {error:#}"
                ));
                None
            }
        };
        let profile = self.ranking_profile(&request.workspace_id).await;
        let (mut candidates, used_embeddings) = self
            .ranked_search(
                SearchRequest {
                    workspace_id: request.workspace_id.clone(),
                    query: search_query.clone(),
                    artifact_types: Vec::new(),
                    languages: Vec::new(),
                    source_ids: Vec::new(),
                    limit: Some(ASK_CANDIDATES),
                    ..Default::default()
                },
                KeywordMode::AnyTerm,
                query_embedding
                    .as_ref()
                    .map(|(model, vector)| (model.as_str(), vector.as_slice())),
                &profile,
            )
            .await?;
        let found = candidates.len();
        candidates.retain(|result| !kept.contains(&result.artifact_id));
        if candidates.len() < found {
            warnings.push(
                "Files in folders closed to CAIRN matched and were left out: their text does not go to a cloud model."
                    .to_owned(),
            );
        }
        if candidates.is_empty() {
            warnings.push("No matching indexed context was found; no provider generation was requested.".to_owned());
            return Ok(AskAnswer {
                answer_markdown: "Indexed context is insufficient for a reliable answer.".to_owned(),
                citations: Vec::new(),
                retrieved_context: candidates,
                confidence: Some(0.0),
                warnings,
            });
        }

        // Search results carry short snippets; the model needs the passages.
        let texts = self
            .storage
            .chunk_texts(
                &candidates
                    .iter()
                    .map(|result| result.chunk_id.clone())
                    .collect::<Vec<_>>(),
            )
            .await?;
        let passage = |result: &SearchResult| {
            texts
                .get(&result.chunk_id)
                .cloned()
                .unwrap_or_else(|| result.snippet.clone())
        };

        // Keyword and vector scores only approximate relevance; the chat model
        // judges it far better, so it picks which candidates fill the context.
        let mut ranked = candidates;
        if ranked.len() > ASK_CONTEXT_PASSAGES {
            let listing = ranked
                .iter()
                .map(|result| format!("{} ({})\n{}", result.title, result.path, passage(result)))
                .collect::<Vec<_>>();
            // The provider of the vectors has these passages already, so a model it has for ranking them comes first (V0.13.65).
            let mut order = None;
            if let Some(settings) = embedding_settings.filter(repomemo_ai::has_reranker) {
                if self
                    .organization_budget_allows(&request.workspace_id, &settings)
                    .await?
                {
                    let characters = listing.iter().map(|text| text.chars().count()).sum();
                    match provider_from_settings(settings)?
                        .rerank(search_query.clone(), listing.clone())
                        .await
                    {
                        Ok(ranking) => {
                            self.storage
                                .record_ai_tokens(
                                    &request.workspace_id,
                                    "embedding",
                                    embeddings::estimated_tokens(characters),
                                )
                                .await?;
                            order = Some(ranking);
                        }
                        Err(error) => {
                            tracing::warn!(error = %error, "The reranker failed; the text model ranks instead")
                        }
                    }
                }
            }
            let order = match order {
                Some(order) => Ok(order),
                None => provider.rerank(search_query.clone(), listing).await,
            };
            match order {
                Ok(order) => {
                    let mut slots = ranked.into_iter().map(Some).collect::<Vec<_>>();
                    ranked = order
                        .into_iter()
                        .filter_map(|index| slots.get_mut(index).and_then(Option::take))
                        .collect();
                }
                Err(error) => warnings.push(format!(
                    "Results were not reranked because the AI provider failed: {error:#}"
                )),
            }
        }
        ranked.truncate(request.limit.map_or(ASK_CONTEXT_PASSAGES, |limit| {
            (limit.max(1) as usize).min(ASK_CONTEXT_PASSAGES)
        }));
        let retrieved_context = ranked;

        let states = self
            .storage
            .workspace_lifecycle_states(&request.workspace_id)
            .await
            .unwrap_or_default();
        let changed = self.changed_dates(&retrieved_context).await;
        let decisions = self
            .storage
            .decision_statuses(&request.workspace_id)
            .await
            .unwrap_or_default();
        let context = retrieved_context
            .iter()
            .enumerate()
            .map(|(index, result)| {
                let text = passage(result).chars().take(ASK_PASSAGE_CHARS).collect::<String>();
                let origin = provenance::Origin {
                    title: &result.title,
                    path: &result.path,
                    artifact_type: &result.artifact_type,
                    start_line: result.start_line,
                    end_line: result.end_line,
                    state: states.get(&result.artifact_id).map(|(state, _)| state.as_str()),
                    changed: changed.get(&result.artifact_id).map(String::as_str),
                    decision: decisions.get(&result.artifact_id).map(String::as_str),
                };
                let text = match provenance::untrusted_label(&result.artifact_type, &result.path) {
                    Some(label) => provenance::quote_untrusted(label, &text),
                    None => text,
                };
                format!("[{}] {}\n{text}", index + 1, origin.line())
            })
            .collect::<Vec<_>>()
            .join("\n\n");
        // What the workspace is for, from its template (V0.2.185); nothing is added without one.
        let focus = match self.effective_template(&request.workspace_id).await {
            Ok(effective) => effective.template.assistant().focus,
            Err(_) => None,
        };
        let answer_markdown = provider
            .generate(GenerateRequest {
                system: Some(agent::ask_system(focus.as_deref())),
                prompt: format!("{}Question: {}", agent::render_history(history), request.question),
                context,
                options: json!({ "temperature": 0.1 }),
            })
            .await?;
        let citations = retrieved_context
            .iter()
            .map(|result| repomemo_domain::Citation {
                locator: result.locator.clone(),
                artifact_id: result.artifact_id.clone(),
                chunk_id: Some(result.chunk_id.clone()),
                title: result.title.clone(),
                path: result.path.clone(),
                start_line: result.start_line,
                end_line: result.end_line,
                confidence: Some(result.score),
                commit: result.commit.clone(),
                last_author: result.last_author.clone(),
                last_changed_at: result.last_changed_at.clone(),
            })
            .collect::<Vec<_>>();
        let confidence = retrieved_context.first().map(|result| result.score.clamp(0.0, 1.0));
        if !used_embeddings && !semantic_configured {
            warnings.push("Answer used keyword search only. An administrator can set up AI for search in Settings so passages are also found by meaning.".to_owned());
        }
        Ok(AskAnswer {
            answer_markdown,
            citations,
            retrieved_context,
            confidence,
            warnings,
        })
    }

    /// When each file behind these results last changed: the commit's date for a repository's file, else when RepoMemo
    /// last saw it change.
    pub(crate) async fn changed_dates(&self, results: &[SearchResult]) -> std::collections::HashMap<String, String> {
        let ids: Vec<String> = results.iter().map(|result| result.artifact_id.clone()).collect();
        let mut dates = self.storage.artifact_changed_dates(&ids).await.unwrap_or_default();
        for result in results {
            if let Some(authored) = &result.last_changed_at {
                dates.insert(result.artifact_id.clone(), authored.clone());
            }
        }
        dates
    }

    async fn import_candidate(
        &self,
        workspace_id: &str,
        candidate: ImportCandidate,
    ) -> std::result::Result<repomemo_storage::StoredArtifact, ImportCandidateError> {
        let path_display = candidate.path.display().to_string();
        let source_root = candidate.source_root.display().to_string();
        let source_name = candidate
            .source_root
            .file_name()
            .and_then(|value| value.to_str())
            .unwrap_or("Imported source")
            .to_owned();

        let source = self
            .storage
            .create_or_get_source(
                workspace_id,
                candidate.source_type.clone(),
                &source_name,
                Some(&source_root),
            )
            .await
            .map_err(|error| ImportCandidateError::new(&path_display, error))?;

        let bytes = tokio::fs::read(&candidate.path)
            .await
            .with_context(|| format!("failed to read {}", candidate.path.display()))
            .map_err(|error| ImportCandidateError::new(&path_display, error))?;
        let content_hash = StorageEngine::content_hash(&bytes);

        self.storage
            .store_blob(&content_hash, &bytes, candidate.mime_type.as_deref())
            .await
            .map_err(|error| ImportCandidateError::new(&path_display, error))?;

        let title = candidate
            .path
            .file_name()
            .and_then(|value| value.to_str())
            .unwrap_or(&candidate.relative_path)
            .to_owned();

        self.storage
            .store_artifact(NewArtifact {
                workspace_id: workspace_id.to_owned(),
                source_id: source.id,
                artifact_type: candidate.artifact_type,
                title,
                path: candidate.relative_path,
                content_hash,
                mime_type: candidate.mime_type,
                language: candidate.language,
                size_bytes: candidate.size_bytes as i64,
                metadata: json!({
                    "original_path": path_display,
                    "source_root": source_root
                }),
            })
            .await
            .map_err(|error| ImportCandidateError::new(&path_display, error))
    }

    async fn index_artifact_inner(&self, summary: &ArtifactSummary) -> Result<ArtifactIndexResult> {
        // A file left out by the workspace's rules stays readable and has no passages (V0.14.141).
        let exclusions = self.storage.index_exclusions(&summary.workspace_id).await?;
        if excluded(&exclusions, &summary.path) {
            self.storage
                .replace_artifact_index(&summary.id, Vec::new(), Vec::new(), INDEXER_VERSION)
                .await?;
            self.storage.forget_derived_of_excluded(&summary.id).await?;
            return Ok(ArtifactIndexResult {
                stage: "excluded".to_owned(),
            });
        }
        let bytes = self.storage.read_artifact_blob(&summary.id).await?;
        let kind = repomemo_ingestion::kind_from_rules(
            &summary.path,
            &summary.title,
            repomemo_domain::decode_text(&bytes).as_deref(),
        );
        let source = bytes.clone();
        let mut facts = facts_off_thread(&summary.path, bytes.clone()).await;
        let text = holds_links(summary).then(|| repomemo_domain::decode_text_lossy(&bytes).into_owned());
        let (mut output, stage) = if matches!(summary.artifact_type, ArtifactType::Image) {
            // The words in the picture first: they need no provider, and stand beside what one says of it (V0.14.23).
            let read = self.recognize_picture(summary, &bytes).await?;
            let (mut output, stage) = match self.vision_provider_for_file(summary).await? {
                Some(settings) => {
                    let picture = ImageAnalysisRequest {
                        prompt: image_analysis_prompt(summary),
                        image_bytes: bytes,
                        mime_type: summary
                            .mime_type
                            .clone()
                            .unwrap_or_else(|| "application/octet-stream".to_owned()),
                    };
                    let description = self.read_by_vision(&summary.workspace_id, settings, picture).await?;
                    (
                        index_image_description(summary, &description),
                        "described_image".to_owned(),
                    )
                }
                None => (
                    index_off_thread(summary, bytes).await?,
                    "image_metadata_only".to_owned(),
                ),
            };
            if let Some(read) = read {
                repomemo_indexer::add_recognized_picture(summary, &mut output, &read);
            }
            (output, stage)
        } else {
            let mut output = index_off_thread(summary, bytes.clone()).await?;
            self.recognize_pages(summary, &bytes, &mut output).await?;
            match self.scan_reader(summary, &output).await? {
                Some(settings) => {
                    let scan = ImageAnalysisRequest {
                        prompt: SCAN_PROMPT.to_owned(),
                        image_bytes: bytes,
                        mime_type: "application/pdf".to_owned(),
                    };
                    let text = self.read_by_vision(&summary.workspace_id, settings, scan).await?;
                    (
                        repomemo_indexer::index_scan(summary, &text),
                        "described_image".to_owned(),
                    )
                }
                None => (output, "chunked_text".to_owned()),
            }
        };
        let speech = self.speech_program.as_deref();
        if let Some(program) = speech.filter(|_| repomemo_ingestion::is_recording(std::path::Path::new(&summary.path)))
        {
            let said = transcribe::transcribe(program, summary, &source).await?;
            let passages = repomemo_indexer::transcript_passages(summary, &said);
            // A recording with no words keeps the passage that finds it by name.
            if !passages.is_empty() {
                output.chunks = passages;
            }
        }
        if let Some(reading) = output.reading.as_mut().filter(|reading| !reading.left_out.is_empty()) {
            let named = self.storage.artifact_mentions(&summary.id, false).await?;
            if named.iter().any(|file| file.kind == ATTACHMENT) {
                reading
                    .left_out
                    .retain(|sentence| !sentence.starts_with(repomemo_ingestion::ATTACHMENTS_APART));
            }
        }
        if output.reading.is_some() {
            facts.get_or_insert_default().reading = output.reading.take();
            self.storage
                .replace_artifact_tables(&summary.id, &output.tables)
                .await?;
        }
        let metadata = self.storage.artifact_metadata(&summary.id).await?;
        if let Some(message) = metadata_text(&metadata, "last_change_message") {
            repomemo_indexer::add_commit_message(summary, &mut output, &message);
        }
        // The code of a notebook is in its passages.
        let notebook = summary.path.to_ascii_lowercase().ends_with(".ipynb");
        let imports = if notebook {
            let code: Vec<&str> = output.chunks.iter().map(|chunk| chunk.text.as_str()).collect();
            repomemo_indexer::import_links(&summary.path, "Notebook", &code.join("\n"))
        } else if summary.artifact_type == ArtifactType::CodeFile {
            let language = summary.language.as_deref().unwrap_or_default();
            repomemo_indexer::import_links(&summary.path, language, &repomemo_domain::decode_text_lossy(&source))
        } else {
            Vec::new()
        };
        if notebook || summary.artifact_type == ArtifactType::CodeFile {
            let links: Vec<(&str, &str)> = imports.iter().map(|link| (link.kind, link.target.as_str())).collect();
            self.storage
                .replace_artifact_links(&summary.workspace_id, &summary.id, &links)
                .await?;
        }
        self.keep_words_beside(summary, &mut output.chunks).await?;
        self.storage
            .replace_artifact_index(&summary.id, output.chunks, output.symbols, INDEXER_VERSION)
            .await?;
        let is_decision = matches!(kind, Some((ArtifactType::Decision, _)));
        self.storage
            .apply_kind_rule(&summary.id, kind, &plain_kind(&summary.path))
            .await?;
        self.storage.set_document_facts(&summary.id, facts.as_ref()).await?;
        if holds_links(summary) {
            let links = repomemo_indexer::extract_links(&summary.path, text.as_deref().unwrap_or_default());
            let links: Vec<(&str, &str)> = links.iter().map(|link| (link.kind, link.target.as_str())).collect();
            self.storage
                .replace_artifact_links(&summary.workspace_id, &summary.id, &links)
                .await?;
            self.read_front_matter_links(summary, text.as_deref().unwrap_or_default())
                .await?;
        }
        // A file that is a decision by its kind holds its record: its status, date and deciders.
        if holds_links(summary) {
            let record = is_decision.then(|| repomemo_ingestion::read_decision(text.as_deref().unwrap_or_default()));
            self.storage
                .set_decision_from_text(&summary.id, record.as_ref())
                .await?;
        }

        Ok(ArtifactIndexResult { stage })
    }

    /// Keeps the words of each passage without their endings beside it (V0.14.74). Code is found by its names.
    async fn keep_words_beside(&self, summary: &ArtifactSummary, chunks: &mut [repomemo_domain::Chunk]) -> Result<()> {
        if summary.artifact_type == ArtifactType::CodeFile {
            return Ok(());
        }
        // A short text says too little of its language: it has that of the workspace.
        let start: Vec<&str> = chunks.iter().take(4).map(|chunk| chunk.text.as_str()).collect();
        let language = match repomemo_retrieval::words::language_of(&start.join("\n")) {
            Some(found) => {
                self.storage.remember_language(&summary.workspace_id, found).await?;
                found.to_owned()
            }
            None => self.storage.word_languages(&summary.workspace_id).await?.remove(0),
        };
        for chunk in chunks {
            let heading = chunk.heading_path.as_deref().unwrap_or_default();
            let beside = repomemo_retrieval::words::beside(&format!("{heading}\n{}", chunk.text), &language);
            if !beside.is_empty() {
                let names = chunk.metadata["identifiers"].as_str().unwrap_or_default();
                chunk.metadata["identifiers"] = json!(format!("{names} {beside}").trim());
            }
        }
        Ok(())
    }

    /// The words Tesseract reads in a picture. An SVG is text already, and is not opened.
    async fn recognize_picture(
        &self,
        summary: &ArtifactSummary,
        bytes: &[u8],
    ) -> Result<Option<repomemo_ingestion::RecognizedText>> {
        let Some(recognizer) = self.text_recognizer.clone() else {
            return Ok(None);
        };
        if summary.path.to_ascii_lowercase().ends_with(".svg") {
            return Ok(None);
        }
        let languages = self.recognition_languages(&summary.workspace_id).await?;
        let bytes = bytes.to_vec();
        let read = tokio::task::spawn_blocking(move || recognizer.read(&bytes, &languages))
            .await
            .context("the text recognition failed")?;
        Ok(read.unwrap_or_else(|error| {
            tracing::warn!(error = %error, artifact_id = %summary.id, "The words in a picture were not read");
            None
        }))
    }

    /// Reads the pages of a PDF that have no text of their own, when Tesseract is here (V0.14.22).
    async fn recognize_pages(
        &self,
        summary: &ArtifactSummary,
        bytes: &[u8],
        output: &mut repomemo_indexer::IndexArtifactOutput,
    ) -> Result<()> {
        let Some(recognizer) = self.text_recognizer.clone() else {
            return Ok(());
        };
        let Some(reading) = output
            .reading
            .as_mut()
            .filter(|_| summary.path.to_ascii_lowercase().ends_with(".pdf"))
        else {
            return Ok(());
        };
        let with_text: std::collections::HashSet<u32> =
            output.chunks.iter().filter_map(repomemo_indexer::page_of).collect();
        let pages = u32::try_from(reading.pages.unwrap_or_default()).unwrap_or(0);
        let mut empty: Vec<u32> = (1..=pages).filter(|page| !with_text.contains(page)).collect();
        if empty.is_empty() {
            return Ok(());
        }
        let languages = self.recognition_languages(&summary.workspace_id).await?;
        let (bytes, wanted) = (
            bytes.to_vec(),
            empty.iter().copied().take(MOST_RECOGNIZED_PAGES).collect::<Vec<_>>(),
        );
        let read = tokio::task::spawn_blocking(move || recognize(&recognizer, &bytes, wanted, &languages))
            .await
            .context("the text recognition failed")?;
        empty.retain(|page| !read.iter().any(|(done, _)| done == page));
        let characters = read.iter().map(|(_, read)| read.text.chars().count()).sum();
        repomemo_ingestion::note_recognized_pages(reading, &empty, characters);
        repomemo_indexer::add_recognized_pages(summary, output, &read);
        Ok(())
    }

    /// The vision provider for a PDF without text, when it can read one (V0.13.48).
    async fn scan_reader(
        &self,
        summary: &ArtifactSummary,
        output: &repomemo_indexer::IndexArtifactOutput,
    ) -> Result<Option<ProviderSettings>> {
        let reading = output.reading.as_ref();
        let locked = reading.is_some_and(|reading| {
            reading
                .left_out
                .iter()
                .any(|said| said == repomemo_ingestion::PROTECTED)
        });
        if locked || !output.chunks.is_empty() || !summary.path.to_ascii_lowercase().ends_with(".pdf") {
            return Ok(None);
        }
        Ok(self
            .vision_provider_for_file(summary)
            .await?
            .filter(repomemo_ai::reads_scans))
    }

    /// The vision provider of a file's workspace, unless the file may not go to it.
    async fn vision_provider_for_file(&self, summary: &ArtifactSummary) -> Result<Option<ProviderSettings>> {
        let Some(settings) = self.vision_provider_for_workspace(&summary.workspace_id).await? else {
            return Ok(None);
        };
        let kept = self.kept_here(&summary.workspace_id, &settings).await?;
        Ok((!kept.contains(&summary.id)).then_some(settings))
    }

    /// What the vision model reads in a picture or a scan, within the workspace's and the organization's limits.
    async fn read_by_vision(
        &self,
        workspace_id: &str,
        settings: ProviderSettings,
        picture: ImageAnalysisRequest,
    ) -> Result<String> {
        if !self.organization_budget_allows(workspace_id, &settings).await? {
            bail!("Your organization used its monthly CAIRN budget. Images are described again next month.");
        }
        let spend = self.spend_ai_call(workspace_id, "vision").await?;
        if !spend.allowed {
            bail!(
                "This workspace reached its daily limit of {} background AI calls. Images are described again tomorrow.",
                spend.limit
            );
        }
        let provider = provider_from_settings(settings)?;
        // Fail fast with a readable reason (Ollama stopped, model
        // missing) instead of waiting on a doomed image request.
        let check = provider
            .test_connection()
            .await
            .context("the image AI provider is not reachable")?;
        if !check.success {
            bail!("{}", check.message);
        }
        let description = provider.analyze_image(picture).await?;
        // The image itself is counted as a thousand tokens beside the words of its description.
        // shortcut: so is a scan, whose pages cost more; count what the provider says once `analyze_image` returns it.
        self.storage
            .record_ai_tokens(
                workspace_id,
                "vision",
                1_000 + embeddings::estimated_tokens(description.chars().count()),
            )
            .await?;
        Ok(description)
    }

    /// The provider that describes images: an enabled provider set up for
    /// vision, or else an enabled provider saved before purposes existed (the
    /// single-provider desktop setup).
    async fn vision_provider_for_workspace(&self, workspace_id: &str) -> Result<Option<ProviderSettings>> {
        let providers = self.storage.list_provider_settings(workspace_id).await?;
        Ok(providers
            .iter()
            .find(|settings| settings.enabled && settings.purpose() == "vision")
            .or_else(|| {
                providers
                    .iter()
                    .find(|settings| settings.enabled && !settings.has_explicit_purpose())
            })
            .filter(|settings| repomemo_ai::may_be_called(settings).is_ok())
            .cloned())
    }
}

/// The key of a workspace's settings that names the languages of its scans.
pub const RECOGNITION_LANGUAGES: &str = "recognition_languages";
/// A page takes a few seconds; those of a longer scan are said not to have been read.
const MOST_RECOGNIZED_PAGES: usize = 1_000;

/// The text of these pages, one entry for each that has some. A page that cannot be read is passed over.
fn recognize(
    recognizer: &repomemo_ingestion::TextRecognizer,
    pdf: &[u8],
    mut pages: Vec<u32>,
    languages: &[String],
) -> Vec<(u32, repomemo_ingestion::RecognizedText)> {
    let mut read: Vec<(u32, repomemo_ingestion::RecognizedText)> = Vec::new();
    while !pages.is_empty() {
        let (pictures, left) = match repomemo_ingestion::page_pictures(pdf, &pages) {
            Ok(found) => found,
            Err(error) => {
                tracing::warn!(error = %error, "The pictures of a scan could not be taken out");
                break;
            }
        };
        pages = left;
        for picture in pictures {
            match recognizer.read(&picture.bytes, languages) {
                Ok(Some(more)) => match read.last_mut().filter(|(page, _)| *page == picture.page) {
                    Some((_, text)) => {
                        text.text.push_str("\n\n");
                        text.text.push_str(&more.text);
                        text.confidence = text.confidence.min(more.confidence);
                    }
                    None => read.push((picture.page, more)),
                },
                Ok(None) => {}
                Err(error) => tracing::warn!(error = %error, page = picture.page, "A page of a scan was not read"),
            }
        }
    }
    read
}

struct ArtifactIndexResult {
    stage: String,
}

/// One artifact that has been checked and has a running job, but is not
/// indexed yet: what a caller holds between `begin_index_artifact` and
/// `finish_index_artifact` (an HTTP handler answers `202` in between).
#[derive(Clone)]
pub struct PendingArtifactIndex {
    pub job: IndexingJobStatus,
    summary: ArtifactSummary,
}

impl PendingArtifactIndex {
    pub fn summary(&self) -> &ArtifactSummary {
        &self.summary
    }
}

/// A workspace re-index that has found what is stale and has a running job.
pub struct PendingWorkspaceIndex {
    pub job: IndexingJobStatus,
    artifacts: Vec<ArtifactSummary>,
}

/// A text a repository sync recorded in an artifact's metadata, such as who last changed the file (V0.3.16).
fn metadata_text(metadata: &serde_json::Value, key: &str) -> Option<String> {
    metadata
        .get(key)
        .and_then(serde_json::Value::as_str)
        .filter(|text| !text.is_empty())
        .map(str::to_owned)
}

/// A document's text as indexing stored it, in order, for the artifact page.
/// `None` when the file has no stored passages to trust (not indexed yet, or
/// changed since: a new version clears `indexed_at`); `Some(None)` when it was
/// indexed and has no text (a scanned PDF).
fn stored_document_text(detail: &ArtifactDetail) -> Option<Option<String>> {
    detail.summary.indexed_at.as_ref()?;
    let mut text = String::new();
    for chunk in &detail.chunks {
        if text.len() > DOCUMENT_PREVIEW_CHARS {
            break;
        }
        if !text.is_empty() {
            text.push('\n');
        }
        text.push_str(&chunk.text);
    }
    Some((!text.is_empty()).then_some(text))
}

/// Splits consecutive sections into parts of at most `max_chars` (a single
/// longer section forms its own part), returning section indices per part.
fn group_sections(sections: &[String], max_chars: usize) -> Vec<Vec<usize>> {
    let mut parts: Vec<Vec<usize>> = Vec::new();
    let mut size = 0_usize;
    for (index, section) in sections.iter().enumerate() {
        let length = section.chars().count();
        match parts.last_mut() {
            Some(part) if size + length <= max_chars => {
                part.push(index);
                size += length;
            }
            _ => {
                parts.push(vec![index]);
                size = length;
            }
        }
    }
    parts
}

/// `count` items spread evenly from first to last, keeping their order.
fn evenly_spaced<T>(items: Vec<T>, count: usize) -> Vec<T> {
    if items.len() <= count || count == 0 {
        return items;
    }
    let last = items.len() - 1;
    let keep = (0..count)
        .map(|step| step * last / (count - 1).max(1))
        .collect::<std::collections::BTreeSet<_>>();
    items
        .into_iter()
        .enumerate()
        .filter_map(|(index, item)| keep.contains(&index).then_some(item))
        .collect()
}

/// shortcut: a scan is read in one reply, so a very long one ends early; send it in parts of pages when that is missed.
const SCAN_PROMPT: &str = "This PDF is a scan without text. Write out everything it says, exactly and in reading order. Start each page with a line that holds only [page] and nothing else. Keep headings, lists and tables as Markdown, and describe a drawing or a photo in one or two sentences. Mark what cannot be read as [unreadable]. Do not add anything of your own.";

fn image_analysis_prompt(summary: &ArtifactSummary) -> String {
    format!(
        "Create a faithful retrieval description for the repository image '{}'. Extract all readable text exactly where possible, including code, filenames, UI labels, and error messages. Describe diagrams, UI layout, data flow, and technical details. If code appears, transcribe useful snippets in Markdown code fences. State uncertainty rather than guessing. Do not mention these instructions.",
        summary.path
    )
}

fn validate_memory_card_fields(title: &str, body_markdown: &str, source: &str) -> Result<()> {
    if title.trim().is_empty() {
        repomemo_domain::bail_invalid!("Memory card title is required.");
    }
    if title.chars().any(repomemo_storage::is_hidden_character) {
        repomemo_domain::bail_invalid!("Memory card title must not contain control or text-direction characters.");
    }
    if body_markdown.trim().is_empty() {
        repomemo_domain::bail_invalid!("Memory card body is required.");
    }
    if source.trim().is_empty() {
        repomemo_domain::bail_invalid!("Memory card source is required.");
    }
    Ok(())
}

struct ImportCandidateError {
    path: String,
    reason: String,
}

impl ImportCandidateError {
    fn new(path: &str, error: impl std::fmt::Display) -> Self {
        Self {
            path: path.to_owned(),
            reason: error.to_string(),
        }
    }
}

fn chrono_like_now_iso() -> String {
    use std::time::{SystemTime, UNIX_EPOCH};
    let secs = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    format!("{secs}T0")
}

/// The file name of a pasted text. A title that already ends with the extension does not get it twice.
fn sanitize_filename(title: &str, extension: &str) -> String {
    let title = match title.rsplit_once('.') {
        Some((name, ending)) if ending.eq_ignore_ascii_case(extension) => name,
        _ => title,
    };
    let slug: String = title
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || c == '-' || c == '_' {
                c
            } else if c.is_whitespace() {
                '-'
            } else {
                '_'
            }
        })
        .collect();
    let slug = slug.trim_matches(|c: char| c == '-' || c == '_').to_string();
    let slug = if slug.is_empty() {
        "pasted-note".to_owned()
    } else {
        slug.to_ascii_lowercase()
    };
    format!("{slug}.{extension}")
}

/// Sets the flag when dropped: the request that started a blocking reading went away.
struct StopOnDrop(Arc<AtomicBool>);

impl Drop for StopOnDrop {
    fn drop(&mut self) {
        self.0.store(true, std::sync::atomic::Ordering::Relaxed);
    }
}

/// Chunks an artifact on a blocking thread: reading a document can take as long as the reader's time limit, and an async
/// worker must not wait that long (V0.11.124).
/// Whether a file's links are read: Markdown, notes and plain text a person wrote. A tracker item's text names things in
/// its own way, which the mentions follow.
fn holds_links(summary: &ArtifactSummary) -> bool {
    let path = summary.path.to_ascii_lowercase();
    summary.artifact_type.is_written_text()
        && [".md", ".mdx", ".note", ".txt"]
            .iter()
            .any(|extension| path.ends_with(extension))
}

impl RepoMemoCore {
    /// The files a document's front matter says it replaces (`supersedes:`) or amends (`amends:`) (V0.11.296). A file that
    /// cannot be found by that name is left out; indexing it again after the other file arrives finds it.
    async fn read_front_matter_links(&self, summary: &ArtifactSummary, text: &str) -> Result<()> {
        let fields = repomemo_ingestion::front_matter_fields(text);
        let mut typed: Vec<(&str, String)> = Vec::new();
        let mut replaces: Vec<String> = Vec::new();
        for (name, value) in &fields {
            let relation = match name.as_str() {
                "supersedes" => "supersedes",
                "amends" => "amends",
                _ => continue,
            };
            for reference in repomemo_ingestion::front_matter_list(value) {
                let found = self
                    .storage
                    .file_named(&summary.workspace_id, &summary.path, &reference)
                    .await?;
                if let Some(id) = found.filter(|id| *id != summary.id) {
                    if relation == "supersedes" {
                        replaces.push(id);
                    } else {
                        typed.push((relation, id));
                    }
                }
            }
        }
        let links: Vec<(&str, &str)> = typed.iter().map(|(relation, id)| (*relation, id.as_str())).collect();
        self.storage
            .replace_front_matter_links(&summary.workspace_id, &summary.id, &links)
            .await?;
        for old in replaces {
            self.storage.supersede_artifact(&old, &summary.id, None).await?;
        }
        Ok(())
    }
}

/// The kind a file has from its extension alone.
pub fn plain_kind(path: &str) -> ArtifactType {
    detect_artifact_type(std::path::Path::new(path)).unwrap_or(ArtifactType::File)
}

/// What a file's properties say. A file whose properties cannot be read is indexed all the same.
async fn facts_off_thread(path: &str, bytes: Vec<u8>) -> Option<repomemo_domain::DocumentFacts> {
    let path = PathBuf::from(path);
    tokio::task::spawn_blocking(move || repomemo_ingestion::document_facts(&path, &bytes))
        .await
        .ok()?
        .ok()
        .flatten()
}

async fn index_off_thread(summary: &ArtifactSummary, bytes: Vec<u8>) -> Result<repomemo_indexer::IndexArtifactOutput> {
    let summary = summary.clone();
    tokio::task::spawn_blocking(move || index_artifact(&summary, &bytes))
        .await
        .context("the indexing task failed")?
}

/// Whether a workspace's rules leave this path out of the index.
fn excluded(patterns: &[String], path: &str) -> bool {
    patterns
        .iter()
        .any(|pattern| repomemo_ingestion::repo::pattern_matches(pattern, path))
}

#[cfg(test)]
mod tests {
    use super::{evenly_spaced, group_sections, metadata_text, read_archive_entries, recent_readings_of, RepoMemoCore};
    use repomemo_domain::{Citation, CreateMemoryCardRequest};
    use std::time::{SystemTime, UNIX_EPOCH};

    #[test]
    fn a_pasted_text_named_like_a_file_keeps_its_name() {
        for (title, name) in [
            ("retry-policy.md", "retry-policy.md"),
            ("Retry Policy.MD", "retry-policy.md"),
            ("Release 1.2", "release-1_2.md"),
            (".md", "pasted-note.md"),
        ] {
            assert_eq!(super::sanitize_filename(title, "md"), name, "{title}");
        }
    }

    #[test]
    fn a_citation_names_who_last_changed_a_repository_file_from_what_the_sync_recorded() {
        let synced = serde_json::json!({ "last_author": "Ada", "last_changed_at": "2026-10-01T09:30:00+00:00", "last_change_commit": "abc" });
        assert_eq!(metadata_text(&synced, "last_author").as_deref(), Some("Ada"));
        assert_eq!(
            metadata_text(&synced, "last_changed_at").as_deref(),
            Some("2026-10-01T09:30:00+00:00")
        );
        // A file that is not a repository's, an empty value and a value that is not text say nothing.
        assert_eq!(metadata_text(&serde_json::json!({}), "last_author"), None);
        assert_eq!(
            metadata_text(&serde_json::json!({ "last_author": "" }), "last_author"),
            None
        );
        assert_eq!(
            metadata_text(&serde_json::json!({ "last_author": 7 }), "last_author"),
            None
        );
        assert_eq!(metadata_text(&serde_json::json!(null), "last_author"), None);
    }

    #[test]
    fn long_files_are_split_into_bounded_parts() {
        let sections = ["aaaa", "bbbb", "cccccccccc", "dd"].map(str::to_owned);
        assert_eq!(group_sections(&sections, 8), vec![vec![0, 1], vec![2], vec![3]]);
        assert_eq!(evenly_spaced((0..10).collect(), 4), vec![0, 3, 6, 9]);
        assert_eq!(evenly_spaced(vec![1, 2], 4), vec![1, 2]);
    }

    /// Timings of the knowledge map and Workspace Health on a large workspace
    /// (V0.1.74 targets: under 2 s on first load). Slow, so on request only:
    /// `cargo test -p repomemo-api --release map_and_health_at_scale -- --ignored --nocapture`
    /// `REPOMEMO_PERF_PASSAGES` sets the size (default 50,000).
    #[tokio::test]
    #[ignore = "a performance run, not a check"]
    async fn map_and_health_at_scale() {
        use std::time::Instant;
        let passages: usize = std::env::var("REPOMEMO_PERF_PASSAGES")
            .ok()
            .and_then(|value| value.parse().ok())
            .unwrap_or(50_000);
        let per_file = 100;
        let dims = 384;
        let data_dir = std::env::temp_dir().join(format!(
            "repomemo-api-scale-{}",
            SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos()
        ));
        let core = RepoMemoCore::boot(data_dir.clone()).await.unwrap();
        let workspace = core.create_workspace("Scale".to_owned()).await.unwrap();
        core.storage()
            .save_provider_settings(repomemo_domain::ProviderSettings {
                id: String::new(),
                workspace_id: Some(workspace.id.clone()),
                provider_type: "ollama".to_owned(),
                name: "Embeddings".to_owned(),
                base_url: Some("http://127.0.0.1:11434".to_owned()),
                model: None,
                embedding_model: Some("perf".to_owned()),
                enabled: true,
                metadata: serde_json::json!({ "purpose": "embedding" }),
                api_key: None,
            })
            .await
            .unwrap();
        let mut seed = 0x9e37_79b9_u64;
        let mut next = move || {
            seed ^= seed << 13;
            seed ^= seed >> 7;
            seed ^= seed << 17;
            (seed % 10_000) as f32 / 10_000.0 - 0.5
        };
        let started = Instant::now();
        let mut batch = Vec::new();
        for file in 0..passages.div_ceil(per_file) {
            let count = per_file.min(passages - file * per_file);
            let text = (0..count)
                .map(|index| {
                    format!(
                        "## Section {index}

Document {file} section {index} covers topic{} and the deploy_{} function.
",
                        (file + index) % 97,
                        (file * 7 + index) % 211
                    )
                })
                .collect::<String>();
            let artifact = core
                .import_text(
                    workspace.id.clone(),
                    format!("Document {file}"),
                    text,
                    Some("Markdown".to_owned()),
                )
                .await
                .unwrap();
            core.index_artifact(artifact.id.clone()).await.unwrap();
            for chunk in core.storage().list_chunks_for_artifact(&artifact.id).await.unwrap() {
                batch.push((chunk.id, (0..dims).map(|_| next()).collect::<Vec<f32>>()));
            }
            if batch.len() >= 2_000 {
                core.storage()
                    .upsert_embeddings(&workspace.id, "perf", std::mem::take(&mut batch))
                    .await
                    .unwrap();
            }
        }
        core.storage()
            .upsert_embeddings(&workspace.id, "perf", batch)
            .await
            .unwrap();
        println!("built {passages} passages in {:?}", started.elapsed());

        let mut full_run = std::time::Duration::ZERO;
        for round in ["first", "second"] {
            let started = Instant::now();
            let map = core.knowledge_map(&workspace.id).await.unwrap();
            println!(
                "knowledge map, {round}: {:?} ({} nodes, {} edges)",
                started.elapsed(),
                map.nodes.len(),
                map.edges.len()
            );
            if round == "first" {
                full_run = started.elapsed();
            }
            let started = Instant::now();
            let health = core.workspace_health(&workspace.id).await.unwrap();
            println!(
                "health, {round}: {:?} ({} findings)",
                started.elapsed(),
                health.findings.len()
            );
            if round == "first" {
                full_run += started.elapsed();
            }
        }

        // One file changes: its passages are re-indexed and re-embedded, and the
        // map and health are asked for again. The target is under a tenth of
        // the first, full run (V0.2.8).
        let listed = core.storage().list_artifacts(&workspace.id).await.unwrap();
        let changed = &listed[listed.len() / 2];
        let chunks = core.storage().list_chunks_for_artifact(&changed.id).await.unwrap();
        core.storage()
            .upsert_embeddings(
                &workspace.id,
                "perf",
                chunks
                    .into_iter()
                    .map(|chunk| (chunk.id, (0..dims).map(|_| next()).collect::<Vec<f32>>()))
                    .collect(),
            )
            .await
            .unwrap();
        let started = Instant::now();
        core.knowledge_map(&workspace.id).await.unwrap();
        core.workspace_health(&workspace.id).await.unwrap();
        let incremental = started.elapsed();
        println!(
            "map and health after one changed file: {incremental:?} ({:.1}% of the full run {full_run:?})",
            incremental.as_secs_f64() / full_run.as_secs_f64() * 100.0
        );
        assert!(
            incremental * 10 < full_run,
            "a one-file change must cost under 10% of a full run"
        );
        let _ = std::fs::remove_dir_all(data_dir);
    }

    /// The knowledge map and Workspace Health keep per-file results between
    /// requests (roadmap P11). Whatever was kept, they must answer exactly what
    /// a cold computation answers, and a one-file change must read one file.
    #[tokio::test]
    async fn the_map_and_health_after_a_change_match_a_cold_computation() {
        let data_dir = std::env::temp_dir().join(format!(
            "repomemo-incremental-{}",
            SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos()
        ));
        let core = RepoMemoCore::boot(data_dir.clone()).await.unwrap();
        let workspace = core.create_workspace("Incremental".to_owned()).await.unwrap();
        core.storage()
            .save_provider_settings(repomemo_domain::ProviderSettings {
                id: String::new(),
                workspace_id: Some(workspace.id.clone()),
                provider_type: "ollama".to_owned(),
                name: "Embeddings".to_owned(),
                base_url: Some("http://127.0.0.1:11434".to_owned()),
                model: None,
                embedding_model: Some("test-embed".to_owned()),
                enabled: true,
                metadata: serde_json::json!({ "purpose": "embedding" }),
                api_key: None,
            })
            .await
            .unwrap();
        // Twelve files in three topics, each embedded along its topic with a
        // small per-file variation.
        let vector = |file: usize, wobble: f32| -> Vec<f32> {
            let topic = file % 3;
            let mut vector = vec![0.05_f32; 6];
            vector[topic * 2] = 1.0;
            vector[topic * 2 + 1] = 0.3 + file as f32 * 0.02 + wobble;
            vector
        };
        let mut artifacts = Vec::new();
        for file in 0..12 {
            let artifact = core
                .import_text(
                    workspace.id.clone(),
                    format!("Note {file}"),
                    format!(
                        "# Note {file}\n\nTopic {} paragraph {file}.\n\n## More\n\nSecond part of note {file}.",
                        file % 3
                    ),
                    Some("Markdown".to_owned()),
                )
                .await
                .unwrap();
            core.index_artifact(artifact.id.clone()).await.unwrap();
            let chunks = core.storage().list_chunks_for_artifact(&artifact.id).await.unwrap();
            core.storage()
                .upsert_embeddings(
                    &workspace.id,
                    "test-embed",
                    chunks.into_iter().map(|chunk| (chunk.id, vector(file, 0.0))).collect(),
                )
                .await
                .unwrap();
            artifacts.push(artifact);
        }
        let ws = workspace.id.as_str();

        let first_map = serde_json::to_value(core.knowledge_map(ws).await.unwrap()).unwrap();
        let first_health = serde_json::to_value(core.workspace_health(ws).await.unwrap()).unwrap();
        assert_eq!(first_map["similarity_available"], true);
        // Nothing changed: the next request reads no file again.
        let listed = core.storage().list_artifacts(ws).await.unwrap();
        assert_eq!(
            core.file_meanings(ws, Some("test-embed"), &listed)
                .await
                .unwrap()
                .refreshed,
            0
        );

        // One file gets new vectors (it moved to another topic).
        let moved = &artifacts[4];
        let chunks = core.storage().list_chunks_for_artifact(&moved.id).await.unwrap();
        core.storage()
            .upsert_embeddings(
                ws,
                "test-embed",
                chunks
                    .into_iter()
                    .map(|chunk| {
                        let mut other = vec![0.05_f32; 6];
                        other[4] = 1.0;
                        other[5] = 0.9;
                        (chunk.id, other)
                    })
                    .collect(),
            )
            .await
            .unwrap();
        let listed = core.storage().list_artifacts(ws).await.unwrap();
        // Exactly the one file written is read again, and then it is current.
        assert_eq!(
            core.file_meanings(ws, Some("test-embed"), &listed)
                .await
                .unwrap()
                .refreshed,
            1
        );
        assert_eq!(
            core.file_meanings(ws, Some("test-embed"), &listed)
                .await
                .unwrap()
                .refreshed,
            0,
            "and then it is current"
        );

        let warm_map = serde_json::to_value(core.knowledge_map(ws).await.unwrap()).unwrap();
        let warm_health = serde_json::to_value(core.workspace_health(ws).await.unwrap()).unwrap();
        core.meaning.clear();
        let cold_map = serde_json::to_value(core.knowledge_map(ws).await.unwrap()).unwrap();
        let cold_health = serde_json::to_value(core.workspace_health(ws).await.unwrap()).unwrap();
        assert_eq!(
            warm_map, cold_map,
            "the map after a change is the map of a cold computation"
        );
        assert_eq!(warm_health, cold_health);
        assert_ne!(
            warm_map["edges"], first_map["edges"],
            "the moved file is linked elsewhere now"
        );
        let _ = first_health;

        // A new file is read, and only it.
        let extra = core
            .import_text(
                ws.to_owned(),
                "Late note".to_owned(),
                "# Late\n\nTopic 1.".to_owned(),
                None,
            )
            .await
            .unwrap();
        core.index_artifact(extra.id.clone()).await.unwrap();
        let listed = core.storage().list_artifacts(ws).await.unwrap();
        let meanings = core.file_meanings(ws, Some("test-embed"), &listed).await.unwrap();
        assert_eq!(meanings.refreshed, 1, "only the new file was read");
        assert_eq!(meanings.counts[&extra.id].0, 1, "its passages are counted");

        drop(core);
        let _ = std::fs::remove_dir_all(data_dir);
    }

    #[tokio::test]
    async fn memory_card_export_includes_the_linked_evidence() {
        let data_dir = std::env::temp_dir().join(format!(
            "repomemo-memory-export-test-{}",
            SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos()
        ));
        let core = RepoMemoCore::boot(data_dir.clone()).await.unwrap();
        let workspace = core.create_workspace("Memory export".to_owned()).await.unwrap();
        let artifact = core
            .import_text(
                workspace.id.clone(),
                "Decision note".to_owned(),
                "Keep the evidence local.".to_owned(),
                Some("Markdown".to_owned()),
            )
            .await
            .unwrap();
        let card = core
            .create_memory_card(CreateMemoryCardRequest {
                workspace_id: workspace.id,
                title: "Local-first decision".to_owned(),
                body_markdown: "The source of truth remains local.".to_owned(),
                source: "manual".to_owned(),
                confidence: None,
                author_user_id: None,
                citations: vec![Citation {
                    locator: None,
                    artifact_id: artifact.id.clone(),
                    chunk_id: None,
                    title: artifact.title,
                    path: artifact.path.clone(),
                    start_line: None,
                    end_line: None,
                    confidence: None,
                    commit: None,
                    last_author: None,
                    last_changed_at: None,
                }],
            })
            .await
            .unwrap();
        let exported = core.export_memory_card(card.id).await.unwrap();
        assert!(exported.contains("# Local-first decision"));
        assert!(exported.contains("## Evidence"));
        assert!(exported.contains(&artifact.path));
        assert!(exported.contains(&format!("artifact `{}`", artifact.id)));
        assert!(exported.contains(&format!("source `{}`", artifact.source_id)));
        assert!(exported.contains("review: active"));

        drop(core);
        let _ = std::fs::remove_dir_all(data_dir);
    }

    #[tokio::test]
    async fn a_local_workspace_is_written_as_an_archive_with_its_memory_and_citations() {
        let data_dir = std::env::temp_dir().join(format!(
            "repomemo-local-archive-test-{}",
            SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos()
        ));
        let core = RepoMemoCore::boot(data_dir.clone()).await.unwrap();
        let workspace = core.create_workspace("Local notes".to_owned()).await.unwrap();
        let artifact = core
            .import_text(
                workspace.id.clone(),
                "Decision note".to_owned(),
                "Keep the evidence local.".to_owned(),
                Some("Markdown".to_owned()),
            )
            .await
            .unwrap();
        core.index_workspace(workspace.id.clone()).await.unwrap();
        let chunk_id = core.get_artifact(artifact.id.clone()).await.unwrap().chunks[0]
            .id
            .clone();
        core.create_memory_card(CreateMemoryCardRequest {
            workspace_id: workspace.id.clone(),
            title: "Local-first decision".to_owned(),
            body_markdown: "The source of truth remains local.".to_owned(),
            source: "manual".to_owned(),
            confidence: None,
            author_user_id: None,
            citations: vec![Citation {
                locator: None,
                artifact_id: artifact.id.clone(),
                chunk_id: Some(chunk_id),
                title: artifact.title.clone(),
                path: artifact.path.clone(),
                start_line: None,
                end_line: None,
                confidence: None,
                commit: None,
                last_author: None,
                last_changed_at: None,
            }],
        })
        .await
        .unwrap();

        let exports = data_dir.join("exports");
        std::fs::create_dir_all(&exports).unwrap();
        let destination = exports.join("local-notes.tar.gz");
        let manifest = core
            .export_workspace_archive(&workspace.id, &destination)
            .await
            .unwrap();
        assert!(destination.is_file());
        assert!(
            !destination.with_extension("part").exists(),
            "no half-written file is left"
        );
        assert_eq!(manifest.workspace_name, "Local notes");
        assert_eq!(manifest.counts.artifacts, 1);
        assert_eq!(manifest.counts.blobs, 1);
        assert_eq!(manifest.counts.memory_cards, 1);
        assert_eq!(manifest.counts.citations, 1);

        // What the server reads: the manifest, the data with its checksum, and the stored file under its hash.
        let entries: std::collections::BTreeMap<String, Vec<u8>> =
            read_archive_entries(std::fs::File::open(&destination).unwrap(), 1 << 26)
                .unwrap()
                .into_iter()
                .collect();
        assert_eq!(entries.len(), 3);
        let written: repomemo_domain::ArchiveManifest = serde_json::from_slice(&entries["manifest.json"]).unwrap();
        assert_eq!(written.format, repomemo_domain::ARCHIVE_FORMAT);
        assert_eq!(
            repomemo_storage::StorageEngine::content_hash(&entries["workspace.json"]),
            written.data_sha256
        );
        let blob = &written.blobs[0];
        assert_eq!(entries[&format!("blobs/{}", blob.hash)], b"Keep the evidence local.");
        let data: repomemo_domain::WorkspaceArchiveData = serde_json::from_slice(&entries["workspace.json"]).unwrap();
        assert_eq!(data.memory_cards[0].title, "Local-first decision");
        assert!(
            data.memory_cards[0].citations[0].chunk.is_some(),
            "the cited passage is named"
        );

        drop(core);
        let _ = std::fs::remove_dir_all(data_dir);
    }

    #[tokio::test]
    async fn a_workspace_missing_stored_content_is_not_written_and_leaves_nothing_behind() {
        let data_dir = std::env::temp_dir().join(format!(
            "repomemo-local-archive-missing-test-{}",
            SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos()
        ));
        let core = RepoMemoCore::boot(data_dir.clone()).await.unwrap();
        let workspace = core.create_workspace("Damaged".to_owned()).await.unwrap();
        let artifact = core
            .import_text(
                workspace.id.clone(),
                "Note".to_owned(),
                "Some text.".to_owned(),
                Some("Markdown".to_owned()),
            )
            .await
            .unwrap();
        let hash = core
            .get_artifact(artifact.id.clone())
            .await
            .unwrap()
            .summary
            .content_hash;
        std::fs::remove_file(core.storage().blob_path_for_hash(&hash)).unwrap();

        let destination = data_dir.join("damaged.tar.gz");
        let error = core
            .export_workspace_archive(&workspace.id, &destination)
            .await
            .unwrap_err();
        assert!(error.to_string().contains("no stored content"), "{error}");
        assert!(!destination.exists());
        assert!(!destination.with_extension("part").exists());
        assert!(core
            .export_workspace_archive("no-such-workspace", &destination)
            .await
            .is_err());

        drop(core);
        let _ = std::fs::remove_dir_all(data_dir);
    }

    #[tokio::test]
    async fn workspace_indexing_skips_artifacts_that_are_already_current() {
        let data_dir = std::env::temp_dir().join(format!(
            "repomemo-incremental-index-test-{}",
            SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos()
        ));
        let core = RepoMemoCore::boot(data_dir.clone()).await.unwrap();
        let workspace = core.create_workspace("Incremental".to_owned()).await.unwrap();
        let first = core
            .import_text(
                workspace.id.clone(),
                "First".to_owned(),
                "# First
One."
                    .to_owned(),
                Some("Markdown".to_owned()),
            )
            .await
            .unwrap();
        assert_eq!(core.artifacts_needing_index().await.unwrap().len(), 1);

        let job = core.index_workspace(workspace.id.clone()).await.unwrap();
        assert_eq!(job.status, "completed");
        assert_eq!(job.progress_total, Some(1));
        let chunk_ids = |detail: repomemo_domain::ArtifactDetail| {
            detail.chunks.into_iter().map(|chunk| chunk.id).collect::<Vec<_>>()
        };
        let indexed_ids = chunk_ids(core.get_artifact(first.id.clone()).await.unwrap());
        assert_eq!(indexed_ids.len(), 1);
        assert!(core.artifacts_needing_index().await.unwrap().is_empty());

        // Nothing is stale, so a second pass does no work and keeps every chunk.
        let job = core.index_workspace(workspace.id.clone()).await.unwrap();
        assert_eq!(job.status, "completed");
        assert_eq!(job.progress_total, Some(0));
        assert_eq!(
            chunk_ids(core.get_artifact(first.id.clone()).await.unwrap()),
            indexed_ids
        );

        // A forced re-index of unchanged content keeps chunk identity too.
        core.index_artifact(first.id.clone()).await.unwrap();
        assert_eq!(chunk_ids(core.get_artifact(first.id).await.unwrap()), indexed_ids);

        drop(core);
        let _ = std::fs::remove_dir_all(data_dir);
    }

    /// V0.2.150: the artifact page of an indexed document shows the stored
    /// passages and starts no reader; one not indexed yet is read once.
    #[tokio::test]
    async fn the_page_of_an_indexed_document_starts_no_reader() {
        let nanos = SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos();
        let data_dir = std::env::temp_dir().join(format!("repomemo-page-readings-{nanos}"));
        let core = RepoMemoCore::boot(data_dir.clone()).await.unwrap();
        let workspace = core.create_workspace("Readings".to_owned()).await.unwrap();
        // A name no other test uses, so only this test's readings are counted.
        let name = format!("page-{nanos}.eml");
        let email = "From: Ada <ada@example.com>\r\nTo: bob@example.com\r\nSubject: Plan\r\nContent-Type: text/plain\r\n\r\nPlease review the plan.\r\n";
        let artifact = core
            .import_upload(workspace.id.clone(), name.clone(), email.as_bytes().to_vec(), None)
            .await
            .unwrap();

        // Not indexed yet: the file is read for the page, once.
        let before = recent_readings_of(&name);
        let page = core.get_artifact(artifact.id.clone()).await.unwrap();
        assert!(page
            .content_preview
            .as_deref()
            .is_some_and(|text| text.contains("Please review the plan")));
        assert_eq!(recent_readings_of(&name), before + 1);

        // Indexed: the page is built from the stored passages.
        core.index_workspace(workspace.id.clone()).await.unwrap();
        let indexed = core.get_artifact(artifact.id.clone()).await.unwrap();
        assert!(!indexed.chunks.is_empty());
        let before = recent_readings_of(&name);
        let page = core.get_artifact(artifact.id.clone()).await.unwrap();
        assert_eq!(
            recent_readings_of(&name),
            before,
            "an indexed document is not read again"
        );
        assert!(page
            .content_preview
            .as_deref()
            .is_some_and(|text| text.contains("Please review the plan")));
        assert!(!page.content_truncated);

        // A new version clears the index, so the page reads the new file.
        let changed = "From: Ada <ada@example.com>\r\nTo: bob@example.com\r\nSubject: Plan\r\nContent-Type: text/plain\r\n\r\nA different plan.\r\n";
        core.replace_artifact_version(&artifact.id, &name, changed.as_bytes().to_vec(), None)
            .await
            .unwrap();
        let page = core.get_artifact(artifact.id).await.unwrap();
        assert!(page
            .content_preview
            .as_deref()
            .is_some_and(|text| text.contains("A different plan")));
        assert_eq!(recent_readings_of(&name), before + 1);

        drop(core);
        let _ = std::fs::remove_dir_all(data_dir);
    }
}
