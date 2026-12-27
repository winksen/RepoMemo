use std::collections::{HashMap, HashSet, VecDeque};
use std::path::{Path, PathBuf};
use std::sync::{Arc, RwLock};

use anyhow::{bail, Context, Result};
use chrono::Utc;
use repomemo_domain::{
    AgentConversation, AgentMessage, AgentReply, AgentRun, AgentStep, AgentStepEvidence, AgentTurn, ArtifactComment,
    ArtifactDetail, ArtifactIndexFailure, ArtifactLifecycle, ArtifactLifecycleEvent, ArtifactSummary, ArtifactType,
    ArtifactVersion, Chunk, Citation, CollaborationTask, Folder, IndexingJobStatus, MemoryCard, MemoryCardDetail,
    MemoryCardSummary, MemoryEvidence, MemoryReviewReason, Milestone, Organization, OrganizationMember,
    OrganizationRole, Project, ProjectReference, ProviderSettings, SavedSearch, SearchRequest, SearchResult,
    SharedNotification, SharedUser, SharedWorkspace, Source, SourceType, Symbol, SymbolKind, SymbolSearchResult,
    TaskChecklistItem, TaskComment, TaskDependency, TaskLabelTag, TaskReference, TaskSummary, Workspace,
    WorkspaceActivityEvent, WorkspaceMember, WorkspaceMembership, WorkspaceOverview, WorkspaceRole, MAX_FOLDER_DEPTH,
};
use serde_json::Value;
use sha2::{Digest, Sha256};
use sqlx::sqlite::{SqliteConnectOptions, SqliteJournalMode, SqlitePoolOptions, SqliteSynchronous};
use uuid::Uuid;

mod access;
mod accounts;
mod activity;
mod agent_corrections;
mod agent_reservations;
mod agent_routines;
mod agent_runs;
mod agent_shares;
mod agent_upkeep;
mod ai_usage;
mod approvals;
mod archive;
mod archive_import;
mod archive_integrations;
mod archive_work;
mod artifact_kinds;
mod artifact_labels;
mod artifact_links;
mod artifact_tables;
mod artifacts;
mod audit_chain;
mod bucket;
mod cairn_abilities;
mod cairn_brief;
mod cairn_catalog;
mod cairn_memory;
mod cairn_preferences;
mod cairn_resolution;
mod cairn_retention;
mod cairn_usage;
mod card_recall;
mod changes;
mod chat;
mod chat_search;
mod collaboration;
mod connector_quarantine;
mod connectors;
mod consistency;
mod credentials;
mod db;
mod decisions;
mod dialect;
mod digests;
mod directory_imports;
mod document_facts;
mod environment;
mod file_store;
mod glossary;
mod idempotency;
mod identity;
mod jobs;
mod knowledge;
mod knowledge_edges;
mod local_device;
mod mail;
mod memory;
mod memory_revisions;
mod mentions;
mod mfa;
mod milestones;
mod organization_cairn;
mod organization_templates;
mod organizations;
mod outbound;
mod outbound_events;
mod own_ai_keys;
mod personal_export;
mod personal_memory;
mod project_references;
mod project_updates;
mod projects;
mod providers;
mod publications;
mod ranking;
mod recurring;
mod repo;
mod review_assignments;
mod search;
mod search_alerts;
mod search_checks;
mod search_context;
mod search_feedback;
mod search_log;
mod search_names;
mod search_pins;
mod secrets;
mod service_accounts;
mod setup;
mod slow_statements;
mod spelling;
mod staging;
mod standing;
pub use vectors::VectorPrecision;
mod stats;
mod system;
mod task_dependencies;
mod task_discussion;
mod task_hierarchy;
mod task_imports;
mod task_labels;
mod task_query;
mod task_references;
mod task_reminders;
mod trash;
mod typed_links;
mod users;
mod vectors;
mod workflow;
mod workspace_archive;
mod workspace_cairn;
mod workspace_cleanup;
mod zones;

pub use access::{PasswordReset, PersonalTokenGrant, StoredInvitation, PERSONAL_TOKEN_PREFIX};
pub use accounts::{Anonymization, Deactivation, OwnedPlace, FORMER_MEMBER};
pub use agent_routines::{next_run_on_or_after, NewRoutine, EVENT_DEBOUNCE_MINUTES, ROUTINES_MAX};
pub use agent_runs::NewAgentRun;
pub use agent_shares::neutralize_for_copy;
pub use agent_upkeep::{AskedQuestion, NewUpkeepFinding, UPKEEP_OPEN_MAX, UPKEEP_PER_PASS_MAX};
pub use ai_usage::{AiSpend, AiUsageRow, BackgroundUsage};
pub use approvals::{StoredApproval, StoredImportedApproval};
pub use archive_import::{ImportedWorkspace, PendingPassage};
pub use audit_chain::{event_hash, AuditBreak, AuditVerification, SealedFields};
pub use bucket::BucketConfig;
pub use cairn_abilities::{AbilityDraft, AbilityInput, CairnAbility, ABILITY_INSTRUCTIONS_CHARS};
pub use cairn_brief::{
    BriefSection, BriefState, CairnBrief, NewBriefSection, BRIEF_SECTIONS, BRIEF_SECTION_CHARS, BRIEF_SOURCES_MAX,
};
pub use cairn_catalog::{
    CairnConnection, CairnConnectionChange, CairnModel, CairnModelChange, CairnSaved, ModelPrices, NewCairnConnection,
    NewCairnModel, CATALOG_NAME_CHARS, CONNECTION_KINDS, MODEL_PURPOSES, TOOL_MODES,
};
pub use cairn_memory::{MemoryFigures, RoutineFigures};
pub use cairn_preferences::{CairnPreferences, ANSWER_LENGTHS};
pub use cairn_resolution::{
    ChangeLimits, McpPolicy, OrganizationBudget, PersonBudget, PersonalMemoryPolicy, ResolvedTextProvider,
    RoutineLimits, TextResolution, CATALOG_PROVIDER_PREFIX,
};
pub use cairn_retention::RetentionCounts;
pub use cairn_usage::UsageGroup;
pub use chat::{NewChatDestination, CHAT_DIGESTS};
pub use chat_search::ChatHit;
pub use connector_quarantine::StoredQuarantine;
pub(crate) use connector_quarantine::NOT_QUARANTINED;
pub use connectors::{ConnectorItemOutcome, ConnectorItemWrite};
pub use credentials::{RepoCredentialInfo, RepoSecret, RepoWebhookInfo};
pub use db::{for_request, Exclusive};
pub use decisions::DecisionRow;
pub use digests::{DigestedFolder, Undigested};
pub use directory_imports::ImportedFile;
pub use environment::{
    inspect_environment, inspect_environment_split, remember_database, remembered_database, EnvironmentState, LOCK_FILE,
};
pub use file_store::FileMove;
use file_store::FileStore;
pub use idempotency::IdempotencyClaim;
pub use identity::{
    identity_confirmation_hash, valid_group_role, FlowGate, GroupChange, GroupMapping, GroupSyncPlan, IdentityProvider,
};
pub use index_exclusions::INDEX_EXCLUSIONS;
pub use jobs::{InterruptedIndexJob, JobKindHistory};
pub use knowledge::{OnboardingFacts, OwnedReview};
pub use mail::{DigestCandidate, DigestNotice, MailOutboxCounts, MailSettingsUpdate, QueuedMail, StoredMailSettings};
pub use memory_revisions::{
    MemoryRestore, RevisionCitation, StoredMemoryRevision, DEFAULT_REVISION_PAGE, MAX_REVISION_PAGE,
};
pub use mentions::{MentionRow, MentionWrite, WorkspaceFileIndex};
pub use mfa::recovery_code_hash;
pub use milestones::NewMilestone;
pub use move_to_postgres::{move_to_postgres, plan_move, MovePlan, Moved};
pub use organization_cairn::{
    Guardrails, OrganizationCairnPolicy, OrganizationCairnSettings, AGENT_MODES, DEFAULT_MAX_CHANGES, MAX_DAILY_RUNS,
    MAX_DAILY_TOKENS, MAX_MONTHLY_DOLLARS, MAX_MONTHLY_TOKENS, MAX_RETENTION_DAYS, ORGANIZATION_MODELS_MAX,
};
pub use organization_cairn::{Welcome, ORGANIZATION_INSTRUCTIONS_CHARS, QUESTIONS_MAX};
pub use organization_templates::StoredOrganizationTemplate;
pub use organizations::StarterSetup;
pub use outbound::{retry_delay_seconds, DueDelivery, MAX_DELIVERY_ATTEMPTS};
pub use outbound_events::{outbound_event, OutboundEvent, OUTBOUND_EVENTS};
pub use personal_memory::PERSONAL_MEMORY_ENTRIES;
pub use pg_tools::restore_postgres;
pub use project_references::MAX_PROJECT_REFERENCES;
pub use project_updates::{NewProjectUpdate, MAX_UPDATE_LINKS};
pub use projects::NewProject;
pub use recurring::{check_schedule, occurrence_dates, NewRecurringTask, MAX_RECURRING_TASKS};
pub use repo::RepoLastChange;
pub use repo::{RepoFileRecord, RepoFileWrite};
pub use review_assignments::{DueReview, ReminderCandidate, ReviewAssignment};
pub use search_context::WORKSPACE_LANGUAGE;
pub use slow_statements::SlowStatement;
pub use task_dependencies::MAX_TASK_DEPENDENCIES;
pub use task_hierarchy::MAX_TASK_DEPTH;
pub use task_imports::{row_fingerprint, ImportedTaskRow};
pub use task_labels::{MAX_LABELS_PER_TASK, MAX_LABELS_PER_WORKSPACE};
pub use task_query::{due_has_passed, DEFAULT_TASK_PAGE, MAX_TASK_PAGE, MAX_VIEWS_PER_USER};
pub use task_references::MAX_TASK_REFERENCES;
pub use task_reminders::TaskReminderCandidate;
pub use workflow::MAX_CUSTOM_STATES;
pub use workspace_cairn::{WorkspaceCairnPolicy, WorkspaceCairnSettings};
pub use zones::day_in;
mod index_exclusions;
mod move_to_postgres;
mod newer;
mod pg_tools;
pub use search_checks::MAX_SEARCH_CHECKS;
pub use search_feedback::{StoredSearchFeedback, CLOSED_RETENTION_DAYS, MAX_OPEN_PER_USER, OPEN_RETENTION_DAYS};
pub use search_log::SEARCH_LOG_DAYS;
use secrets::SecretBox;
pub use secrets::{restrict_to_owner, KEY_FILE_NAME as SECRET_KEY_FILE_NAME, MIN_MASTER_KEY_CHARS};
pub use setup::SetupState;
pub use staging::{PartedUpload, StagedBlob, StagedBlobWriter};
pub use standing::Standing;
pub use stats::{
    ArtifactQuery, ArtifactSort, ArtifactStats, DashboardBreakdown, DashboardCount, DashboardCounts, KindFilter,
};
pub use system::{AdminPromotion, StoredSystemSetting, UserAccess};
pub use trash::{RestoredCitation, StoredTrashItem, TrashRestore, TRASH_MAX_ITEMS, TRASH_RETENTION_DAYS};
pub use users::RefreshOutcome;

mod embeddings;
mod engine;
mod helpers;
mod rows;
pub use embeddings::*;
pub use engine::{check_database, database_name, database_tls_warning, migration_progress};
pub use helpers::*;
pub use newer::upgrade_backup_suffix;
pub(crate) use rows::*;

/// The database file inside an environment folder.
const DATABASE_FILE: &str = "repomemo.sqlite";
/// The folder inside a separate blob folder where received files wait (V0.4.4).
pub(crate) const STAGING_DIR: &str = ".incoming";
static MIGRATOR: sqlx::migrate::Migrator = sqlx::migrate!("./migrations");

/// The same schema for PostgreSQL (ADR 0011): a baseline equal to SQLite's after migration 0115, then every later migration in
/// both dialects. The backend chooses which of the two runs.
#[allow(dead_code)] // Until the engine opens on PostgreSQL, only its tests run it.
static POSTGRES_MIGRATOR: sqlx::migrate::Migrator = sqlx::migrate!("./migrations/postgres");

/// How long SQLite waits for a competing writer before failing with
/// `database is locked`. Background indexing, embedding and syncs write
/// concurrently with requests, so the default of a few seconds is too short.
const BUSY_TIMEOUT: std::time::Duration = std::time::Duration::from_secs(15);

/// Observer invoked whenever a job row is created or updated. The shared
/// server registers one to fan events into its SSE bus; local desktop use
/// keeps the default no-op observer and pays no per-write cost.
pub trait JobObserver: Send + Sync {
    fn on_job_changed(&self, job: &IndexingJobStatus);
}

/// Observer invoked after each workspace activity insert. The server uses
/// it to push live-updates to SSE subscribers.
pub trait ActivityObserver: Send + Sync {
    fn on_activity_recorded(&self, event: &WorkspaceActivityEvent);
}

/// What happened to one account that its open pages should hear about (V0.11.45). It names things, never their content.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum AccountChange {
    /// A notification was made for the person: a mention, an assignment, an inbox proposal and the like.
    Notification { kind: String, workspace_id: Option<String> },
    /// A CAIRN run of theirs ended.
    Run {
        workspace_id: String,
        conversation_id: String,
        state: String,
    },
}

impl AccountChange {
    pub fn event_name(&self) -> &'static str {
        match self {
            AccountChange::Notification { .. } => "notification",
            AccountChange::Run { .. } => "run",
        }
    }

    pub fn workspace_id(&self) -> Option<&str> {
        match self {
            AccountChange::Notification { workspace_id, .. } => workspace_id.as_deref(),
            AccountChange::Run { workspace_id, .. } => Some(workspace_id),
        }
    }
}

/// Observer invoked after a notification or a CAIRN run is written, with the account it belongs to.
pub trait AccountObserver: Send + Sync {
    fn on_account_change(&self, user_id: &str, change: AccountChange);
}

#[derive(Debug, Clone)]
pub struct StorageConfig {
    pub data_dir: PathBuf,
    /// Where the database file lives (V0.4.4); `None` keeps it in `data_dir`.
    pub db_dir: Option<PathBuf>,
    /// Where the stored files live; `None` keeps them in `data_dir/blobs`. Received files wait in a folder
    /// of their own beside them, so that storing one is a rename on one volume.
    pub blob_dir: Option<PathBuf>,
    /// A bucket of an object store that keeps the stored files instead (V0.12.147).
    pub bucket: Option<BucketConfig>,
    /// Where backups are made and kept; `None` keeps them in `data_dir/backups`.
    pub backup_dir: Option<PathBuf>,
    /// Key material used to encrypt secrets (AI provider API keys) at rest.
    /// When `None`, a random key is kept in `secret.key` in the data
    /// directory, created on first use.
    pub master_key: Option<String>,
    /// Connections that serve reads (search, lists, pages). Writes go through
    /// one connection of their own, so a burst of reads never waits for a
    /// write lock and writers never queue behind each other inside SQLite.
    pub read_connections: u32,
    /// Memory the in-memory vector indexes may hold, in MiB; 0 turns them off
    /// and meaning searches scan the database.
    pub vector_index_mb: u32,
    /// How those copies keep their values.
    pub vector_precision: VectorPrecision,
    /// The page cache of each read connection, in MiB (SQLite's own is about 2 MiB); 0 keeps SQLite's.
    pub read_cache_mb: u32,
    /// How much of the database each read connection may map into memory, in MiB; 0 turns it off.
    pub read_mmap_mb: u32,
    /// A PostgreSQL address (ADR 0011). `None` keeps SQLite, in `db_dir`.
    pub database_url: Option<String>,
    /// How PostgreSQL's connections are kept.
    pub postgres: PostgresPool,
}

/// How the server uses PostgreSQL: its connections (V0.12.106) and its roles (V0.12.109).
#[derive(Debug, Clone)]
pub struct PostgresPool {
    /// Connections for requests. Background work has a third as many besides, at least 2.
    pub connections: u32,
    /// How long a request waits for a free connection before it is refused.
    pub acquire_timeout: std::time::Duration,
    /// How long a connection may stay unused before it is closed; zero keeps it.
    pub idle_timeout: std::time::Duration,
    /// The address of the role that owns the tables: it runs the migrations, and the server's own role needs no right to change
    /// the schema. `None`: the server's role does both.
    pub owner_url: Option<String>,
    /// Lets the server run as a superuser of the database.
    pub allow_superuser: bool,
}

impl Default for PostgresPool {
    fn default() -> Self {
        let processors = std::thread::available_parallelism().map_or(4, |count| count.get() as u32);
        Self {
            connections: (processors * 2).clamp(8, 32),
            acquire_timeout: std::time::Duration::from_secs(5),
            idle_timeout: std::time::Duration::from_secs(600),
            owner_url: None,
            allow_superuser: false,
        }
    }
}

impl StorageConfig {
    pub fn new(data_dir: impl Into<PathBuf>) -> Self {
        Self {
            data_dir: data_dir.into(),
            db_dir: None,
            blob_dir: None,
            bucket: None,
            backup_dir: None,
            master_key: None,
            read_connections: DEFAULT_READ_CONNECTIONS,
            vector_index_mb: DEFAULT_VECTOR_INDEX_MB,
            vector_precision: VectorPrecision::default(),
            read_cache_mb: DEFAULT_READ_CACHE_MB,
            read_mmap_mb: DEFAULT_READ_MMAP_MB,
            database_url: None,
            postgres: PostgresPool::default(),
        }
    }
}

/// The page cache of each read connection unless the operator says otherwise.
pub const DEFAULT_READ_CACHE_MB: u32 = 32;

/// Memory-mapped reads of each read connection unless the operator says otherwise.
pub const DEFAULT_READ_MMAP_MB: u32 = 256;

/// How many connections serve reads unless the operator says otherwise.
pub const DEFAULT_READ_CONNECTIONS: u32 = 4;

/// Memory for vector indexes unless the operator says otherwise: a workspace
/// of 50,000 passages with 768-dimensional vectors takes about 150 MiB.
pub const DEFAULT_VECTOR_INDEX_MB: u32 = 512;

/// What a blob garbage-collection pass removed.
#[derive(Debug, Clone, Default)]
pub struct BlobCollection {
    /// Content hashes whose blob was deleted.
    pub removed: Vec<String>,
    pub bytes: i64,
}

/// The database that holds the data and how it is doing.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct DatabaseState {
    /// `SQLite` or `PostgreSQL`.
    pub backend: &'static str,
    pub version: String,
    pub bytes: u64,
    /// SQLite's write-ahead log. PostgreSQL's belongs to its whole server and is not read.
    pub log_bytes: u64,
    /// Connections this server has open, and the most it opens.
    pub connections: u32,
    pub connection_limit: u32,
    /// PostgreSQL's tables most read from end to end since its figures began: where an index may be missing.
    pub scanned_tables: Vec<ScannedTable>,
}

#[derive(Debug, Clone, serde::Serialize)]
pub struct ScannedTable {
    pub name: String,
    pub scans: i64,
    pub rows_read: i64,
}

#[derive(Clone)]
pub struct StorageEngine {
    /// The connections: the one that writes and the ones that only read (ADR 0011).
    db: db::Db,
    /// The address of the PostgreSQL database, for its own tools; none on SQLite.
    database_url: Option<String>,
    data_dir: PathBuf,
    db_dir: PathBuf,
    files: FileStore,
    /// Where files being received wait: always on the volume of the stored ones.
    staging_dir: PathBuf,
    backup_dir: PathBuf,
    secrets: SecretBox,
    /// Serialises blob writes with blob garbage collection, so a blob that is
    /// being stored again is never deleted underneath the writer.
    blob_lock: Arc<tokio::sync::Mutex<()>>,
    /// Passage vectors held in memory for meaning search.
    vectors: Arc<vectors::VectorCache>,
    /// What was written to passages and vectors, for derived results.
    vector_changes: Arc<vectors::VectorChanges>,
    job_observer: Arc<RwLock<Option<Arc<dyn JobObserver>>>>,
    activity_observer: Arc<RwLock<Option<Arc<dyn ActivityObserver>>>>,
    account_observer: Arc<RwLock<Option<Arc<dyn AccountObserver>>>>,
}

impl std::fmt::Debug for StorageEngine {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("StorageEngine")
            .field("data_dir", &self.data_dir)
            .field("files", &self.files)
            .finish_non_exhaustive()
    }
}

/// A page of the tasks assigned to a person, with their totals (V0.11.422).
#[derive(Debug, Clone, Default)]
pub struct AssignedTasks {
    pub tasks: Vec<CollaborationTask>,
    pub total: i64,
    pub overdue: i64,
}

#[derive(Debug, Clone, Default)]
pub struct NewCollaborationTask {
    pub title: String,
    pub description: String,
    pub status: String,
    pub priority: String,
    pub assignee_user_id: Option<String>,
    pub artifact_id: Option<String>,
    /// The project to put the task in. `None` leaves it as it is (no project on a new task); `Some(None)` removes it.
    pub project_id: Option<Option<String>>,
    /// Like `project_id`: `None` leaves the milestone as it is, `Some(None)` removes it.
    pub milestone_id: Option<Option<String>>,
    /// Like `project_id`: `None` leaves the parent as it is, `Some(None)` removes it.
    pub parent_task_id: Option<Option<String>>,
    /// The named workflow state (V0.7.11). `None` keeps the task's state while its status still matches it and otherwise puts
    /// it in the built-in state of the status; `Some(None)` is the built-in state; `Some(Some(id))` a named one.
    pub state_id: Option<Option<String>>,
    pub due_at: Option<String>,
    /// The version the save started from (V0.7.6). `None` saves without the check and overwrites whatever is there.
    pub expected_version: Option<i64>,
}

/// The result of saving a task: saved, or refused because it changed since the version the save started from.
#[derive(Debug, Clone)]
pub enum TaskUpdate {
    Saved(Box<CollaborationTask>),
    /// Refused; holds the task as it is now.
    Stale(Box<CollaborationTask>),
}

#[derive(Debug, Clone)]
pub struct ChunkMention {
    pub chunk_id: String,
    pub artifact_id: String,
    pub text: String,
    pub start_line: Option<i64>,
    pub end_line: Option<i64>,
}

#[derive(Debug, Clone)]
pub struct NewSavedSearch {
    pub name: String,
    pub query: String,
    pub artifact_types: Vec<ArtifactType>,
    pub languages: Vec<String>,
    pub source_ids: Vec<String>,
    pub result_limit: i64,
}

#[derive(Debug, Clone)]
pub struct NewTaskChecklistItem {
    pub body: String,
}

#[derive(Debug, Clone, Default)]
pub struct WorkspaceCollaborationCounts {
    pub open_tasks: i64,
    pub in_progress_tasks: i64,
    pub blocked_tasks: i64,
    pub completed_tasks: i64,
    pub overdue_tasks: i64,
    pub comments: i64,
}

/// Figures for the Overview that no other count carries (V0.3.18).
#[derive(Debug, Clone, Default)]
pub struct WorkspaceReviewFigures {
    /// Linked git repositories, and how many of them finished their last sync.
    pub repositories: i64,
    pub repositories_in_sync: i64,
    /// Files whose lifecycle was reviewed since the day asked for.
    pub reviewed_recently: i64,
    /// Files that repeat the exact content of another file of the workspace (the second and later copies).
    pub duplicate_files: i64,
}

#[derive(Debug, Clone)]
pub struct SaveArtifactLifecycle {
    pub status: String,
    pub owner_user_id: Option<String>,
    pub review_note: String,
    pub superseded_by_artifact_id: Option<String>,
}

#[derive(Debug, Clone)]
pub struct NewSharedNotification {
    pub user_id: String,
    pub workspace_id: Option<String>,
    pub notification_type: String,
    pub title: String,
    pub body: String,
    pub href: String,
}

#[derive(Debug, Clone)]
pub struct NewArtifact {
    pub workspace_id: String,
    pub source_id: String,
    pub artifact_type: ArtifactType,
    pub title: String,
    pub path: String,
    pub content_hash: String,
    pub mime_type: Option<String>,
    pub language: Option<String>,
    pub size_bytes: i64,
    pub metadata: Value,
}

#[derive(Debug, Clone)]
pub struct StoredArtifact {
    pub artifact: ArtifactSummary,
    pub created: bool,
}

#[derive(Debug, Clone)]
pub struct StoredUser {
    pub user: SharedUser,
    pub password_hash: String,
}

#[derive(Debug, Clone)]
pub struct UserProfile {
    pub user: SharedUser,
    pub created_at: String,
    pub updated_at: String,
    pub last_connected_at: Option<String>,
}

#[cfg(test)]
mod tests;
#[cfg(test)]
mod tests_postgres;
