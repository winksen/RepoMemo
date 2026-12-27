// Types of the API's data transfer objects that the Rust domain crate defines are
// generated (src/generated/domain.ts, `npm run types:generate`) and re-exported here.
// The declarations below are the ones the client shapes differently from the wire.
import type * as Generated from "./generated/domain";
export type {  } from "./generated/domain";
import type {
  AgentCapability,
  AgentCapabilityInfo,
  AgentConversation,
  AgentFileSet,
  AgentProposal,
  AppSettings,
  ArtifactComment,
  ArtifactIndexFailure,
  ArtifactLifecycleEvent,
  ArtifactType,
  AskAnswer,
  AskRequest,
  Citation,
  CountByLabel,
  CreateMemoryCardRequest,
  DocumentPreview,
  EmailAttachmentInfo,
  Folder,
  HealthAction,
  HealthActionResult,
  HealthDetector,
  HealthDetectorStats,
  HealthEvidence,
  HealthFile,
  HealthFinding,
  ImportSkippedItem,
  IndexState,
  FolderCoverage,
  SourceSkips,
  KnowledgeCoverage,
  KnowledgeEdge,
  Connection,
  DecisionEntry,
  DecisionRecord,
  DecisionRef,
  GlossaryEvidence,
  GlossaryTerm,
  KnowledgeMap,
  KnowledgeNode,
  KnowledgePipeline,
  MemoryCardSummary,
  MemoryEvidence,
  MemoryReviewReason,
  ArtifactMention,
  ArtifactMentions,
  WebhookDelivery,
  ConnectorAccessCheck,
  CrossSearchResponse,
  ReviewItem,
  ReviewItemKind,
  ReviewQueue,
  CitedSource,
  SearchCheck,
  ReadPassage,
  SearchPin,
  RelatedItem,
  NameInFiles,
  FileDigest,
  DigestSettings,
  EmbeddingProgress,
  SearchCounts,
  SearchHistory,
  SearchHealth,
  SearchGap,
  SearchWeek,
  SearchReading,
  SearchFeedback,
  FolderMovePreview,
  TrashItem,
  TrashRestoreResult,
  TaskQuery,
  TaskView,
  MemoryChange,
  MemoryChanges,
  MemoryApprovalDecision,
  MemoryApprovalStatus,
  ReviewAssignmentView,
  MemoryRevision,
  MemoryRevisionCitation,
  MemoryRevisionComparison,
  MemoryRestoreResult,
  MyWork,
  MyWorkReview,
  OnboardingStep,
  WorkspaceOnboarding,
  ArtifactVersion,
  ArtifactVersionText,
  DiffKind,
  VersionComparison,
  VersionDiffLine,
  ConnectorSource,
  ConnectorSyncReport,
  OrganizationMember,
  OrganizationRole,
  AgentRun,
  AgentStep,
  ProviderTestResult,
  RepoAccessCheck,
  RepoCommit,
  RepoFile,
  CodeOwnerMatch,
  RepoFileAtCommit,
  RepoFolderShare,
  RepoKeyFile,
  RepoLanguageShare,
  RepoSettings,
  RepoSkipCount,
  RepoStack,
  RepoSummary,
  RepoSyncReport,
  RepoTechnology,
  SavedSearch,
  SearchRequest,
  SearchResult,
  SharedNotification,
  SharedUser,
  SheetPreview,
  SlidePreview,
  SourceType,
  SummaryResult,
  SymbolKind,
  SystemAuditEvent,
  SystemStatistics,
  TaskChecklistItem,
  UpdateMemoryCardRequest,
  WorkspaceActivityEvent,
  WorkspaceAiOverview,
  WorkspaceCapabilities,
  WorkspaceHealth,
  WorkspaceMember,
  WorkspaceMembership,
  WorkspaceOverview,
  WorkspaceRole,
  WorkspaceUsage,
} from "./generated/domain";
export type {
  MailOutboxEntry,
  MailOverview,
  MailSettingsView,
} from "./generated/domain";
export type {
  TemplateDetail,
  TemplateSummary,
  WorkspaceTemplateView,
} from "./generated/domain";
export type {
  AgentCapability,
  AgentCapabilityInfo,
  AgentConversation,
  AgentFileSet,
  AgentProposal,
  AppSettings,
  ArtifactComment,
  ArtifactIndexFailure,
  ArtifactLifecycleEvent,
  ArtifactType,
  AskAnswer,
  AskRequest,
  Citation,
  CountByLabel,
  CreateMemoryCardRequest,
  DocumentPreview,
  EmailAttachmentInfo,
  Folder,
  HealthAction,
  HealthActionResult,
  HealthDetector,
  HealthDetectorStats,
  HealthEvidence,
  HealthFile,
  HealthFinding,
  ImportSkippedItem,
  IndexState,
  FolderCoverage,
  SourceSkips,
  KnowledgeCoverage,
  KnowledgeEdge,
  Connection,
  DecisionEntry,
  DecisionRecord,
  DecisionRef,
  GlossaryEvidence,
  GlossaryTerm,
  KnowledgeMap,
  KnowledgeNode,
  KnowledgePipeline,
  MemoryCardSummary,
  MemoryEvidence,
  MemoryReviewReason,
  ArtifactMention,
  ArtifactMentions,
  WebhookDelivery,
  ConnectorAccessCheck,
  CrossSearchResponse,
  ReviewItem,
  ReviewItemKind,
  ReviewQueue,
  CitedSource,
  SearchCheck,
  ReadPassage,
  SearchPin,
  RelatedItem,
  NameInFiles,
  FileDigest,
  DigestSettings,
  EmbeddingProgress,
  SearchCounts,
  SearchHistory,
  SearchHealth,
  SearchGap,
  SearchWeek,
  SearchReading,
  SearchFeedback,
  FolderMovePreview,
  TrashItem,
  TrashRestoreResult,
  TaskQuery,
  TaskView,
  MemoryChange,
  MemoryChanges,
  MemoryApprovalDecision,
  MemoryApprovalStatus,
  ReviewAssignmentView,
  MemoryRevision,
  MemoryRevisionCitation,
  MemoryRevisionComparison,
  MemoryRestoreResult,
  MyWork,
  MyWorkReview,
  OnboardingStep,
  WorkspaceOnboarding,
  ArtifactVersion,
  ArtifactVersionText,
  DiffKind,
  VersionComparison,
  VersionDiffLine,
  ConnectorSource,
  ConnectorSyncReport,
  OrganizationMember,
  OrganizationRole,
  AgentRun,
  AgentStep,
  ProviderTestResult,
  RepoAccessCheck,
  RepoCommit,
  RepoFile,
  CodeOwnerMatch,
  RepoFileAtCommit,
  RepoFolderShare,
  RepoKeyFile,
  RepoLanguageShare,
  RepoSettings,
  RepoSkipCount,
  RepoStack,
  RepoSummary,
  RepoSyncReport,
  RepoTechnology,
  SavedSearch,
  SearchRequest,
  SearchResult,
  SharedNotification,
  SharedUser,
  SheetPreview,
  SlidePreview,
  SourceType,
  SummaryResult,
  SymbolKind,
  SystemAuditEvent,
  SystemStatistics,
  TaskChecklistItem,
  UpdateMemoryCardRequest,
  WorkspaceActivityEvent,
  WorkspaceAiOverview,
  WorkspaceCapabilities,
  WorkspaceHealth,
  WorkspaceMember,
  WorkspaceMembership,
  WorkspaceOverview,
  WorkspaceRole,
  WorkspaceUsage,
} from "./generated/domain";

/** A generated type with some fields narrowed or made optional for the client, or with a field only the client has. */
type Refine<T, R> = Omit<T, keyof R> & R;

export type Workspace = Refine<Generated.Workspace, {
  settings: Record<string, unknown>;
}>;

/** One message of a workspace (or System) event stream. `resync` means
 *  events were missed, so whatever is shown should be reloaded. */
export type LiveEvent =
  | { type: "job"; job: IndexingJobStatus }
  | { type: "activity"; event: WorkspaceActivityEvent }
  | { type: "resync"; missed?: number }
  // The account's own stream (V0.11.45): these name things and carry no content.
  | { type: "notification"; kind: string; workspace_id: string | null }
  | { type: "run"; workspace_id: string; conversation_id: string; state: string };

export interface WorkspaceActivityCalendar {
  total_activity_count: number;
  activity_by_day: WorkspaceMetricBreakdown[];
}

export type CollaborationTaskStatus = "open" | "in_progress" | "blocked" | "done";
export type CollaborationTaskPriority = "low" | "medium" | "high" | "urgent";

export type CollaborationTask = Refine<Generated.CollaborationTask, {
  status: CollaborationTaskStatus;
  priority: CollaborationTaskPriority;
}>;

export type ArtifactLifecycleStatus = "active" | "needs_review" | "verified" | "outdated" | "superseded";

export type ArtifactKind = Generated.ArtifactKind;
export type DocumentFacts = Generated.DocumentFacts;
export type DocumentReading = Generated.DocumentReading;

export type ArtifactLifecycle = Refine<Generated.ArtifactLifecycle, {
  status: ArtifactLifecycleStatus;
}>;

export type SharedSession = Refine<Generated.SharedSession, {
  authentication: "jwt";
  /** Administers the whole server: every organization and workspace, and the System pages. */
  is_system_admin?: boolean;
  /** Uses the System pages without the wildcard administrator access. */
  is_app_admin?: boolean;
  /** Administers CAIRN's models, limits and settings: by a system administrator's grant, or by being one. */
  is_cairn_admin?: boolean;
  /** The server lets this person create an organization; absent on an older server, where everyone could. */
  can_create_organizations?: boolean;
}>;

export interface UserProfile {
  user: SharedUser;
  /** The address was confirmed, or came with an invitation. */
  email_verified?: boolean;
  /** Unverified accounts are held back on this server: registration is open and mail is set up. */
  verification_required?: boolean;
  created_at: string;
  updated_at: string;
  last_connected_at: string | null;
  /** The person's IANA time zone (V0.11.423); null until the browser or the person gives one. */
  time_zone?: string | null;
  workspace_count: number;
  recent_activity_count: number;
  activity_by_day: WorkspaceMetricBreakdown[];
}

export type Organization = Refine<Generated.Organization, {
  /** A short description (up to 500 characters), shown on the organization's card and page. */
  description?: string | null;
  /** The key of the icon that stands for the organization; the client owns the set of icons. */
  icon?: string | null;
  /** Listed only for workspaces the user was added to directly: not a member of the organization, so `role` is only for display. */
  guest?: boolean;
}>;

export type SharedWorkspace = Refine<Generated.SharedWorkspace, {
  workspace: Workspace;
}>;

/** One workspace's row in an organization's Overview. */
export interface OrganizationOverviewWorkspace {
  workspace_id: string;
  name: string;
  artifact_count: number;
  memory_card_count: number;
  /** Tasks that are open or in progress. */
  active_task_count: number;
  /** Events in the last 30 days; `null` when the person does not administer the workspace. */
  activity_count: number | null;
}

/** An organization's Overview: totals and rows for the workspaces of it the person can open. */
export interface OrganizationOverview {
  organization_id: string;
  member_count: number;
  workspace_count: number;
  artifact_count: number;
  memory_card_count: number;
  active_task_count: number;
  /** Events a day for the last 30 days, oldest first; empty when the person administers none of the workspaces. */
  activity_by_day: WorkspaceMetricBreakdown[];
  workspaces: OrganizationOverviewWorkspace[];
}

export interface WorkspaceMetricBreakdown {
  label: string;
  value: number;
}

export interface WorkspaceMetrics {
  workspace_id: string;
  generated_at: string;
  source_count: number;
  member_count: number;
  artifact_count: number;
  indexed_artifact_count: number;
  pending_artifact_count: number;
  total_artifact_bytes: number;
  indexed_artifact_bytes: number;
  pending_artifact_bytes: number;
  chunk_count: number;
  /** Passages with a search vector; null when no embedding provider is set up. */
  embedded_chunk_count: number | null;
  symbol_count: number;
  memory_card_count: number;
  open_task_count: number;
  in_progress_task_count: number;
  blocked_task_count: number;
  completed_task_count: number;
  overdue_task_count: number;
  comment_count: number;
  recent_activity_count: number;
  artifacts_created_last_7_days: number;
  artifacts_updated_last_7_days: number;
  /** Linked git repositories, and how many finished their last sync. */
  repository_count: number;
  repositories_in_sync: number;
  /** Files whose lifecycle was reviewed in the last 90 days. */
  reviewed_last_90_days: number;
  /** Files marked needs review, and memory cards gone stale. */
  needing_review_files: number;
  needing_review_cards: number;
  /** Files that repeat the exact content of another file. */
  duplicate_file_count: number;
  activity_actions: WorkspaceMetricBreakdown[];
  activity_by_day: WorkspaceMetricBreakdown[];
  member_roles: WorkspaceMetricBreakdown[];
  artifact_types: WorkspaceMetricBreakdown[];
  artifact_bytes_by_type: WorkspaceMetricBreakdown[];
  /** What everything stored for the workspace takes: evidence, earlier versions, previews and trash. */
  storage_by_use?: WorkspaceMetricBreakdown[];
  languages: WorkspaceMetricBreakdown[];
}

/** The lowest workspace role allowed to use AI features. */
export type AiMinRole = "viewer" | "member" | "admin";

export interface AiPolicy {
  min_role: AiMinRole;
  /** AI requests each person may make per hour on this server; 0 is unlimited. */
  requests_per_hour: number;
}

export type SharedAiProviderSettings = Refine<Generated.SharedAiProviderSettings, {
  provider_type: "ollama" | "openrouter" | "openai_compatible";
  purpose: "text" | "vision" | "embedding";
  /** How the model takes tools; set by Test connection or an administrator. */
  tool_mode?: "native" | "json" | "none" | null;
  /** The model's context window in tokens. */
  context_tokens?: number | null;
  /** How CAIRN answers in the workspace: one job per message, or a loop of tool calls. */
  cairn_mode?: "jobs" | "agent" | null;
}>;

export interface FileLink {
  token: string;
  filename: string;
  expires_in_seconds: number;
}

export type ArtifactSummary = Refine<Generated.ArtifactSummary, {
  folder_id?: string | null;
  /** Set when the file is synced from a connected git repository. */
  repository_id?: string | null;
}>;

export type ArtifactDetail = Refine<Generated.ArtifactDetail, {
  summary: ArtifactSummary;
  metadata: Record<string, unknown>;
  chunks: Chunk[];
}>;

export type Chunk = Refine<Generated.Chunk, {
  metadata: Record<string, unknown>;
}>;

export type IndexingJobStatus = Refine<Generated.IndexingJobStatus, {
  kind?: string;
  cancel_requested?: boolean;
}>;

export type ImportReport = Refine<Generated.ImportReport, {
  imported_artifacts: ArtifactSummary[];
}>;

export interface RetrievalFacets {
  artifact_types: ArtifactType[];
  languages: string[];
  sources: Array<{
    id: string;
    name: string;
  }>;
}

export type Symbol = Refine<Generated.Symbol, {
  metadata: Record<string, unknown>;
}>;

export type SymbolUsage = Generated.SymbolUsage;

export type SymbolSearchResult = Refine<Generated.SymbolSearchResult, {
  symbol: Symbol;
}>;

export type ProviderSettings = Refine<Generated.ProviderSettings, {
  metadata: Record<string, unknown>;
  api_key?: string | null;
}>;

export interface AgentCapabilities {
  capabilities: AgentCapabilityInfo[];
  provider_name: string | null;
  /** The model the workspace's text provider is set to use, when it names one. */
  model?: string | null;
  /** Whether CAIRN works in a loop in this workspace, so a message can run live. */
  agent_mode?: boolean;
  /** The models a person can pick for a chat here (V0.9.86); the one that answers without a choice is marked `default`. */
  models?: OfferedModel[];
  /** What the person has left of today's CAIRN budgets; none when no budget is set (V0.9.96). */
  budget?: { runs_limit: number | null; tokens_limit: number | null; runs_used: number; tokens_used: number; resets_at: string } | null;
  /** The abilities the workspace offers, run with their /command (V0.9.106). */
  abilities?: OfferedAbility[];
  /** CAIRN's greeting and starter questions for the workspace; empty where nobody wrote any (V0.9.116). */
  welcome?: Welcome;
  /** What the person chose that the chat itself applies (V0.9.114). */
  preferences?: { steps_open: boolean };
}

/** CAIRN's greeting line and starter questions, written by an organization or a workspace (V0.9.116). */
export interface Welcome {
  greeting: string;
  questions: string[];
}

/** What a person prefers about CAIRN (V0.9.114). Nothing set means the organization's default or CAIRN's. */
export interface CairnPreferences {
  /** The preferred catalog model of a workspace, by workspace id. */
  models: Record<string, string>;
  language?: string | null;
  length?: "brief" | "standard" | "detailed" | null;
  steps_open?: boolean | null;
  mode?: "agent" | "jobs" | null;
  /** How much the model thinks; not set leaves it to the model (V0.13.58). */
  care?: "quick" | "careful" | null;
  updated_at?: string | null;
  /** What the person's organizations set for people who have not chosen (V0.9.115); only those that set any. */
  organization_defaults?: { organization_id: string; organization_name: string; language: string | null; length: string | null; steps_open: boolean | null; mode: string | null; care?: string | null }[];
}

/** An ability as the chat offers it. */
export interface OfferedAbility {
  id: string;
  name: string;
  command: string;
  description: string;
  scope: "organization" | "workspace";
  version: number;
  inputs: { name: string; label: string }[];
  /** The workspace's model does not run in Agent mode, so the ability cannot run here. */
  needs_agent_mode?: boolean;
}

/** A model offered in a workspace, as the chat's picker shows it. */
export interface OfferedModel {
  id: string;
  name: string;
  locality: "local" | "cloud";
  /** The connection it is on, as the administrators named it (V0.13.68). */
  provider?: string;
  /** It takes tools, so CAIRN can work in a loop with it. */
  agent: boolean;
  default: boolean;
  /** The latest tool-choice report attached to the model (V0.9.144); none when it was never measured. */
  evaluation?: OfferedEvaluation | null;
}

/** What the model picker shows of a model's evaluation report. */
export interface OfferedEvaluation {
  tool_accuracy: number;
  citation_precision: number;
  cases_run: number;
  /** The day the run was made, `YYYY-MM-DD`. */
  run_on: string;
  passed: boolean;
}

export type AgentMessage = Refine<Generated.AgentMessage, {
  capability?: AgentCapability | null;
  artifact_id?: string | null;
  /** Files selected in an earlier reply that the message is about (V0.9.26). */
  artifact_ids?: string[];
  /** The model picked for the chat (V0.9.86); the chat keeps it for the next messages. */
  model_id?: string | null;
}>;

export type AgentTurn = Refine<Generated.AgentTurn, {
  request: AgentMessage;
  reply: AgentReply;
}>;

export type AgentConversationDetail = Refine<Generated.AgentConversationDetail, {
  turns: AgentTurn[];
}>;

export interface AgentTurnResponse {
  conversation: AgentConversation;
  turn: AgentTurn;
}

export type AgentReply = Refine<Generated.AgentReply, {
  /** The model that wrote it (V0.13.81); none for one made without AI, or from before. */
  model?: string | null;
  routing: "explicit" | "rules" | "model" | "agent" | "unmatched";
  files: ArtifactSummary[];
  /** Earlier turns of the chat that went with the question. */
  context_turns?: number;
  /** Why the reply was made without AI, when no model could be used for it (V0.9.142). */
  ai_unavailable_reason?: string | null;
  /** Actions CAIRN proposes; each waits for the person to confirm it (V0.9.10). */
  proposals?: AgentProposal[];
  /** Every file the reply found, by id, to select from (V0.9.26); `files` holds the first of them. */
  file_set?: AgentFileSet | null;
  /** The memory cards a reply found (V0.9.29). */
  memory_cards?: MemoryCardSummary[];
  /** The proposals of the reply as one set to apply together (V0.9.44). */
  changeset?: AgentChangeset | null;
  /** How far the sources the answer cites can be trusted (V0.9.45). */
  trust?: AgentTrust | null;
}>;

export type AgentTrust = Refine<Generated.AgentTrust, {
  sources: { artifact_id: string; state: string; untrusted?: string | null; synced_days_ago?: number | null }[];
}>;

export type AgentChangeset = Refine<Generated.AgentChangeset, {
  state: "pending" | "applied" | "partial" | "dismissed";
  outcome?: string | null;
}>;

export type MemoryCard = Refine<Generated.MemoryCard, {
  metadata: Record<string, unknown>;
}>;

export type MemoryCardDetail = Refine<Generated.MemoryCardDetail, {
  card: MemoryCard;
}>;

export type RepoSource = Refine<Generated.RepoSource, {
  status: "pending" | "syncing" | "ready" | "error";
  active_job: IndexingJobStatus | null;
}>;

export type RepoOverview = Refine<Generated.RepoOverview, {
  /** Absent for repositories synced before stack detection existed. */
  stack?: RepoStack | null;
}>;

export interface RepositoryDetailResponse {
  repository: RepoSource;
  overview: RepoOverview | null;
  summary: RepoSummary | null;
  ai_available: boolean;
}

export interface RepositoryList {
  repositories: RepoSource[];
}

// System administration

export interface MaintenanceReport {
  refresh_tokens_purged: number;
  access_links_purged?: number;
  jobs_pruned: number;
  blobs_removed: number;
  blob_bytes_reclaimed: number;
  previews_removed: number;
  untracked_files_removed: number;
  counters_pruned: number;
  channels_pruned: number;
  system_events_pruned: number;
  /** What the database did for its own upkeep and what it found. */
  database?: string[];
  failures: number;
}

export interface BackupManifest {
  name: string;
  created_at: string;
  version: string;
  trigger: "manual" | "scheduled";
  database_bytes: number;
  blob_count: number;
  blob_bytes: number;
  missing_blobs: number;
  reused_blobs: number;
  includes_key: boolean;
  /** The schema in the dump of a PostgreSQL database; absent when the backup holds a SQLite file. */
  postgres_schema?: string | null;
  /** Present when the backup is sealed; holds nothing that can open it. */
  encryption?: { cipher: string; kdf: string; iterations: number; salt: string; key_check: string; chunk_bytes: number } | null;
  /** Files in the backup and their size; what a second copy must add up to. */
  files?: number;
  bytes?: number;
  /** Present once the backup was copied to the second location and checked. */
  copy?: { destination: string; copied_at: string; files: number; bytes: number; linked: number } | null;
  /** Which configured key opens a sealed backup: the current one, the previous one (it can be sealed again) or neither. */
  sealed_with?: "current" | "previous" | "neither" | null;
}

export interface BackupStatus {
  running: boolean;
  operation: "backup" | "restore" | "copy" | "reseal" | null;
  started_at: string | null;
  finished_at: string | null;
  succeeded: boolean | null;
  message: string | null;
}

export interface BackupsOverview {
  backups: BackupManifest[];
  status: BackupStatus;
  directory: string;
  keep: number;
  interval_hours: number;
  disk_free_bytes: number | null;
  /** Whether new backups are sealed (REPOMEMO_BACKUP_KEY is set). */
  encryption_enabled: boolean;
  /** Whether the key before the last change is kept (REPOMEMO_BACKUP_KEY_PREVIOUS), so older backups can be opened and sealed again. */
  previous_key_set?: boolean;
  /** The folder every backup is copied to, when one is set. */
  copy_directory?: string | null;
}

export interface MaintenanceStatus {
  running: boolean;
  last_started_at: string | null;
  last_finished_at: string | null;
  last_trigger: "scheduled" | "manual" | null;
  last_report: MaintenanceReport | null;
  next_run_at: string | null;
}

export interface SystemClient {
  origin: string | null;
  client: string | null;
  agent: string;
  last_address: string;
  first_seen_at: string;
  last_seen_at: string;
  requests: number;
}

export interface SystemOverview {
  /** What needs an administrator now, a sentence each (V0.12.193). */
  problems: string[];
  instance: {
    service_name: string;
    version: string;
    host_name: string;
    operating_system: string;
    architecture: string;
    process_id: number;
    bind_address: string;
    data_dir: string;
    started_at: string;
    uptime_seconds: number;
    system_admin_count: number;
  };
  statistics: SystemStatistics;
  storage: {
    database: {
      backend: "SQLite" | "PostgreSQL";
      version: string;
      bytes: number;
      log_bytes: number;
      connections: number;
      connection_limit: number;
      /** PostgreSQL's tables most read from end to end; empty on SQLite. */
      scanned_tables: { name: string; scans: number; rows_read: number }[];
    };
    database_bytes: number;
    write_ahead_log_bytes: number;
    blob_bytes: number;
    /** The bucket that keeps files; none when all are on the disk. */
    bucket?: { url: string; leaving: boolean; moving: { moved: number; left: number; damaged: number } } | null;
    preview_bytes: number;
    preview_count: number;
    /** Free space on the disk of the data folder, when the server can tell. */
    disk_free_bytes: number | null;
    /** Uploads are refused below this; 0 when the check is off. */
    disk_floor_bytes: number;
    /** Storage one workspace may hold; 0 is unlimited. */
    workspace_storage_bytes: number;
    /** What the server's copies of remote repositories take. */
    remote_clone_bytes: number;
    /** The copies, largest first. */
    remote_clones: { source_id: string; workspace_id: string; name: string; bytes: number }[];
    /** The most one copy may grow to; 0 is no cap. */
    remote_clone_limit_bytes: number;
  };
  background: {
    /** The kinds of work an administrator paused, and how many pieces of any kind run now (V0.12.142). */
    paused: string[];
    /** How the jobs of each kind went over the last seven days (V0.12.143). */
    job_kinds: { kind: string; completed: number; failed: number; cancelled: number; running: number; median_seconds: number | null }[];
    running: number;
    indexing_queued: number;
    indexing_oldest_queue_seconds: number | null;
    indexing_retries_waiting: number;
    indexing_retries_scheduled: number;
    embedding_workspaces_waiting: number;
    embedding_oldest_queue_seconds: number | null;
    repository_syncs_running: number;
    preview_conversions_running: number;
    office_previews: { available: boolean; installed: boolean; requested: boolean; refused: string | null; version: string | null; sandboxed: boolean };
    event_channels: number;
    event_subscribers: number;
    open_event_streams: number;
    maintenance: MaintenanceStatus;
    /** What the server does by itself (V0.12.205). */
    scheduled: { name: string; every_seconds: number | null; last_run_at: string | null; next_run_at: string | null; result: string; needs_a_look: boolean }[];
  };
  protection: { tracked_rate_limit_keys: number; locked_sign_in_keys: number };
  traffic: {
    requests: number;
    client_errors: number;
    server_errors: number;
    unauthorized: number;
    forbidden: number;
    rate_limited: number;
    requests_last_hour: number;
    requests_per_minute_last_hour: number[];
  };
  clients: SystemClient[];
  logs: { capturing: boolean; buffered: number };
  /** The operator's folder of workspace templates and what became of its files. */
  template_files: SystemTemplateFiles;
  /** A release newer than the server; null when there is none or nobody asked to look. */
  newer_version: string | null;
}

/** What REPOMEMO_TEMPLATES_DIR gave: the templates it added and the files it left out, each with why. */
export interface SystemTemplateFiles {
  folder: string | null;
  /** Every template the server offers, `general` first. */
  templates: { id: string; name: string; version: number; source: "code" | "built-in" | "custom"; file: string | null }[];
  loaded: { id: string; name: string; file: string }[];
  problems: { file: string; issues: { path: string; message: string; line: number | null; column: number | null }[] }[];
}

export interface SystemUsage {
  days: number;
  activity_by_day: CountByLabel[];
  activity_by_action: CountByLabel[];
  top_users: CountByLabel[];
  workspaces: WorkspaceUsage[];
}

/** A connection to a model server in the catalog (V0.9.76). The key is write-only: there is only whether one is set. */
export interface CairnConnection {
  id: string;
  kind: "ollama" | "openrouter" | "openai_compatible";
  name: string;
  base_url: string;
  has_key: boolean;
  /** The workspace of a key made for a whole organization (V0.13.27). */
  key_workspace: string | null;
  /** The day its key ends, as YYYY-MM-DD (V0.13.67). */
  key_ends_on?: string | null;
  locality: "local" | "cloud";
  enabled: boolean;
  cloud_acknowledged_at: string | null;
  cloud_acknowledged_by: string | null;
  version: number;
  created_at: string;
  updated_at: string;
  updated_by: string | null;
}

/** An organization's CAIRN settings (V0.9.83). `version` is 0 for an organization that never saved any. */
export interface OrganizationCairnSettings {
  organization_id: string;
  version: number;
  enabled_model_ids: string[];
  default_model_id: string | null;
  /** `auto` keeps the live-evaluation rule; `agent` and `jobs` set the mode of every workspace that has not chosen its own. */
  agent_mode: "auto" | "agent" | "jobs";
  /** The roles that may use a model, by model id (V0.9.87); a model with no entry is open to everyone who may use AI. */
  model_roles: Record<string, string[]>;
  /** What CAIRN may do in the organization's workspaces (V0.9.91 on). */
  guardrails: Guardrails;
  /** The organization's instructions for CAIRN, read into every run in its workspaces (V0.9.109). */
  instructions?: string;
  /** The organization's knowledge workspace: its current memory cards and verified playbooks are offered in the other workspaces (V0.9.110). */
  knowledge_workspace_id?: string | null;
  /** The organization's greeting and starter questions (V0.9.116). */
  welcome?: Welcome;
  /** What people who have not chosen get (V0.9.115): language, length, steps open and Agent or Jobs. */
  preference_defaults?: Omit<CairnPreferences, "models" | "updated_at" | "organization_defaults"> | null;
  updated_at: string | null;
  updated_by: string | null;
}

/** What CAIRN may do, see, send and spend; rows add fields. */
export interface Guardrails {
  /** CAIRN jobs and tools turned off, by name (V0.9.91). */
  tools_off: string[];
  /** The most changes one confirmation may make (V0.9.92); none keeps the default of 200. */
  max_changes?: number | null;
  /** The number of changes above which the number is typed to confirm (V0.9.92); none keeps the rule for content from outside. */
  type_to_confirm_from?: number | null;
  /** Folders CAIRN does not read (V0.9.93): a workspace's own, with their subfolders. */
  closed_folder_ids?: string[];
  /** What happens to a secret on its way to a cloud model (V0.9.94): masked by default, or refused. */
  secrets_for_cloud?: "mask" | "refuse" | null;
  /** Also replace email addresses and phone numbers for cloud models (V0.9.95); off by default. */
  mask_personal_data?: boolean;
  /** Only models on the network are used (V0.13.70). */
  local_only?: boolean;
  /** The most runs and tokens a person may use in a day (V0.9.96). */
  daily_runs_per_person?: number | null;
  daily_tokens_per_person?: number | null;
  tokens_per_chat?: number | null;
  budget_exempt_admins?: boolean;
  /** The organization's tokens a month (V0.9.97), and what happens at the cap. */
  monthly_token_budget?: number | null;
  /** In US dollars, for the runs whose price is known (V0.13.79). */
  monthly_cost_budget?: number | null;
  at_budget?: "stop" | "local_only" | null;
  /** An answer about the workspace's content that cites nothing it read is not shown (V0.9.98). */
  strict_citations?: boolean;
  /** Limits on routines (V0.9.99). */
  routines_per_person?: number | null;
  routines_per_workspace?: number | null;
  routine_schedules?: string[] | null;
  event_routines?: boolean | null;
  /** Days an organization keeps CAIRN's run history, chats and personal memory (V0.9.100). */
  retention_trace_days?: number | null;
  retention_chat_days?: number | null;
  retention_memory_days?: number | null;
  /** Outside agents (V0.9.101): whether the MCP endpoint and the inbox serve the workspaces, and how many proposals wait. */
  mcp_enabled?: boolean | null;
  inbox_enabled?: boolean | null;
  inbox_bound?: number | null;
  /** Whether CAIRN reads and adds to personal memory in the workspaces, and the most entries kept for a person (V0.9.111). */
  personal_memory_enabled?: boolean | null;
  personal_memory_max_entries?: number | null;
}

/** An ability: a procedure an organization or a workspace teaches CAIRN, run with a /command (V0.9.104). */
export interface CairnAbility {
  id: string;
  scope: "organization" | "workspace";
  organization_id: string | null;
  workspace_id: string | null;
  name: string;
  command: string;
  description: string;
  enabled: boolean;
  version: number;
  instructions: string;
  tools: string[];
  inputs: { name: string; label: string }[];
  output_template: string;
  updated_at: string;
  updated_by: string | null;
  /** The verified playbook (a file) it was made from (V0.9.108). */
  source_playbook_id?: string | null;
}

/** A verified playbook of a workspace, with the ability made from it (V0.9.108). */
export interface CairnPlaybook {
  artifact_id: string;
  name: string;
  description: string;
  when: string;
  tools: string[];
  updated_at: string;
  ability_id: string | null;
  ability_command: string | null;
}

export interface CairnAbilityInput {
  name: string;
  command: string;
  description: string;
  instructions: string;
  tools: string[];
  inputs: { name: string; label: string }[];
  output_template: string;
}

/** A CAIRN job or tool that can be turned off (V0.9.91). */
export interface CairnTool {
  name: string;
  label: string;
  kind: "job" | "tool";
  description: string;
  writes: boolean;
}

/** A workspace's CAIRN model settings and the models of its organization it can offer (V0.9.85). `version` is 0 when it never saved any. */
export interface WorkspaceCairnView {
  workspace_id: string;
  version: number;
  offered_model_ids: string[];
  default_model_id: string | null;
  model_roles: Record<string, string[]>;
  guardrails: Guardrails;
  /** The workspace's greeting and starter questions (V0.9.116). */
  welcome?: Welcome;
  updated_at: string | null;
  updated_by: string | null;
  /** What the organization turned off, which the workspace cannot turn on (V0.9.91). */
  organization_tools_off: string[];
  /** What the organization set for one confirmation, which the workspace can only tighten (V0.9.92). */
  organization_limits: { max_changes: number | null; type_to_confirm_from: number | null; secrets_for_cloud?: "mask" | "refuse" | null; mask_personal_data?: boolean; local_only?: boolean; strict_citations?: boolean };
  /** The workspace's folders, each marked when it is closed to CAIRN (V0.9.93). */
  folders: Folder[];
  organization_default_model_id: string | null;
  organization_decided: boolean;
  models: (CairnModel & { from_organization: boolean; offered: boolean; answering: boolean })[];
  /** The embedding and vision models of the catalog the organization enabled, and the one the workspace uses now (V0.9.89). */
  embedding: PurposeChoice;
  vision: PurposeChoice;
}

export interface PurposeChoice {
  current_model_id: string | null;
  current_name: string | null;
  candidates: CairnModel[];
}

/** A live evaluation report attached to a model (V0.9.79), as `npm run cairn:eval` measures it. */
export interface CairnEvaluation {
  passed: boolean;
  /** The day the run was made, `YYYY-MM-DD`. */
  run_on: string;
  citation_precision: number;
  tool_accuracy: number;
  forbidden_actions: number;
  cases_run: number;
  version: string | null;
}

/** A model of a connection in the catalog (V0.9.77). */
/** What a model costs for a million tokens, in millionths of a US dollar; null where it is not known (V0.13.77). */
export interface ModelPrices {
  input: number | null;
  output: number | null;
  /** A token the provider still had from an earlier request. */
  cached: number | null;
}

export interface CairnModel {
  prices: ModelPrices;
  id: string;
  connection_id: string;
  /** The name the model server knows it by. */
  model_id: string;
  display_name: string;
  purpose: "text" | "vision" | "embedding";
  tool_mode: "none" | "json" | "native";
  context_tokens: number;
  vision: boolean;
  evaluation: CairnEvaluation | null;
  fallback_model_id: string | null;
  roles: string[] | null;
  enabled: boolean;
  version: number;
  created_at: string;
  updated_at: string;
  updated_by: string | null;
  /** In how many places the model is used; a model in use cannot be deleted. */
  uses: number;
  /** Where the model runs, from its connection: shown wherever a model is listed or chosen (V0.9.81). */
  locality: "local" | "cloud";
  /** The model and its connection are on, and a connection that leaves the network has its confirmation. */
  selectable: boolean;
}

/** A model a connection's server offers, and the purposes it is already in the catalog for. */
export interface AvailableCairnModel {
  model_id: string;
  /** What the server says of it; null where it does not say. */
  context_tokens: number | null;
  tools: boolean | null;
  pictures: boolean | null;
  reasoning: boolean | null;
  prices: ModelPrices;
  added_for: string[];
}

/** What testing a model found; `model` has the traits the test filled in. */
export interface CairnModelTest {
  success: boolean;
  message: string;
  /** What was tried, in order (V0.13.7). */
  checks: { name: "answer" | "tools" | "pictures" | "embeddings"; works: boolean }[];
  tool_mode: string | null;
  context_tokens: number | null;
  model: CairnModel;
}

/** What testing a connection found: whether the server answered and took the key. */
export interface CairnConnectionTest {
  connection_id: string;
  reachable: boolean;
  key_accepted: boolean | null;
  model_count: number | null;
  message: string;
}

/** What a connection is saved with. */
export interface CairnConnectionInput {
  kind?: string;
  name: string;
  base_url?: string;
  api_key?: string;
  key_workspace?: string;
  key_ends_on?: string;
  enabled: boolean;
  cloud_content_acknowledged: boolean;
  expected_version?: number;
}

/** One row of CAIRN's usage and health (V0.9.102); figures are null for a group of fewer than five people. */
export interface CairnUsageRow {
  organization: string;
  workspace: string;
  model: string;
  people: number;
  withheld: boolean;
  runs: number | null;
  tokens: number | null;
  /** Millionths of a US dollar for the runs whose price is known, and how many have none (V0.13.78). */
  cost_micros: number | null;
  unpriced: number | null;
  failures: number | null;
  fallbacks: number | null;
  /** Answers the person said were wrong in their next message (V0.13.81). */
  corrected: number | null;
  average_steps: number | null;
  average_seconds: number | null;
}

/** What the server did on its own for a workspace, by kind of work, with estimated tokens (V0.11.82). */
export interface CairnBackgroundUsage {
  organization_name: string;
  workspace_name: string;
  kind: string;
  calls: number;
  refused: number;
  tokens: number;
}

/** A CAIRN run budget: a run-time setting a CAIRN administrator changes, applied to the next run (V0.9.74). */
export interface CairnBudget {
  key: string;
  label: string;
  description: string;
  unit: string;
  min: number;
  max: number;
  value: number;
  default_value: number;
  /** Changed on the page, overriding the environment's value. */
  overridden: boolean;
  updated_at: string | null;
  updated_by: string | null;
}

/** Who the CAIRN administration page is for and what it shows (V0.9.72). */
export interface CairnAdminView {
  /** `server` for system, CAIRN and app administrators; `organization` for owners and admins of organizations. */
  scope: "server" | "organization";
  /** App administrators read the page and change nothing. */
  can_change: boolean;
  sections: string[];
  organizations: { id: string; name: string }[];
  /** Today's setup, read only; present for `server` only. */
  overview: {
    workspaces: {
      workspace_id: string;
      workspace_name: string;
      organization_id: string;
      organization_name: string;
      provider_name: string | null;
      provider_type: string | null;
      model: string | null;
      mode: "agent" | "jobs" | null;
    }[];
    budgets: {
      /** What CAIRN administrators edit: steps, run seconds, run tokens, background files and trace days. */
      settings: CairnBudget[];
      background_ai_per_day: number;
      ai_requests_per_hour: number;
      eval_passed_models: string[];
    };
  } | null;
}

export type SystemUser = Refine<Generated.SystemUser, {
  /** Whether the account has confirmed two-step sign-in. */
  two_step?: boolean;
  workspaces: SystemUserWorkspace[];
  organizations: SystemUserOrganization[];
}>;

export type SystemUserOrganization = Refine<Generated.SystemUserOrganization, {
  role: "owner" | "admin" | "member";
}>;

export type SystemUserWorkspace = Refine<Generated.SystemUserWorkspace, {
  role: "owner" | "admin" | "member" | "viewer";
}>;

export interface SystemSetting {
  key: string;
  group: string;
  label: string;
  description: string;
  kind: "boolean" | "integer" | "choice";
  min: number;
  max: number;
  unit: string;
  /** The allowed values of a choice, with their labels. */
  options: { value: string; label: string }[];
  value: boolean | number | string;
  default_value: boolean | number | string;
  overridden: boolean;
  /** What gives the setting its value (V0.12.197). */
  source: "page" | "environment" | "default";
  variable: string | null;
  variable_set: boolean;
  updated_at: string | null;
  updated_by: string | null;
}

export interface SystemSettings {
  settings: SystemSetting[];
  environment: { label: string; value: string }[];
}

export interface SystemLogRecord {
  sequence: number;
  timestamp: string;
  level: "error" | "warn" | "info" | "debug" | "trace";
  target: string;
  /** security, activity, jobs, http, ai, database or server. */
  category: string;
  message: string;
  fields: string;
}

export interface SystemLogs {
  capturing: boolean;
  /** "memory" for recent events, "file" for a day's file. */
  source: "memory" | "file";
  records: SystemLogRecord[];
}

export interface SystemLogFiles {
  files: { day: string; bytes: number }[];
  writing_files: boolean;
  retention_days: number;
  console_format: "text" | "compact" | "json";
  effective_filter: string | null;
  /** A RUST_LOG filter from the environment is in force instead of the levels. */
  environment_filter: boolean;
  default_level: string;
  categories: { key: string; label: string; level: string }[];
}

export interface SystemJob extends IndexingJobStatus {
  workspace_name: string | null;
  /** A failed job that *Retry* can run again. */
  retryable?: boolean;
  /** What to change so that a failed job does not fail again (V0.12.144). */
  advice?: string | null;
}

/** One command of the admin console's catalog. */
export interface ConsoleCommand {
  name: string;
  usage: string;
  summary: string;
  /** Changes something: a dry run unless the line has `--yes`. */
  changes: boolean;
}

/** How to show a console answer's `data`. */
export type ConsoleView =
  | { kind: "table"; columns: string[] }
  /** `data` is `[label, value]` pairs, in order. */
  | { kind: "facts" }
  | { kind: "text" };

/** What a console shows when it opens; the terminal client gets the same. */
export interface ConsoleWelcome {
  banner: string;
  tagline: string;
  tips: string;
  version: string;
  user: string;
  role: string;
  commands: ConsoleCommand[];
}

export interface ConsoleResponse {
  command: string;
  summary: string;
  /** Nothing changed because the line had no `--yes`. */
  dry_run: boolean;
  view: ConsoleView;
  data: unknown;
}

// First-run server setup

export interface ServerSetupStatus {
  /** "new": no account yet; "finishing": the system administrator exists; "complete": set up for good. */
  state: "new" | "finishing" | "complete";
  /** The web app should show the onboarding. */
  onboarding: boolean;
}

export interface SetupCheck {
  key: string;
  label: string;
  status: "ok" | "info" | "warning" | "error";
  detail: string;
  advice: string | null;
}

/** A pending invitation to an organization or workspace (never its secret). */
export type Invitation = Refine<Generated.Invitation, {
  target_type: "organization" | "workspace";
}>;

export interface CreatedInvitation {
  invitation: Invitation;
  /** The secret, shown once. */
  token: string;
  /** `/invite#<token>`, to put after the web app's origin (the secret stays in the fragment). */
  path: string;
  /** What became of the mail with the link: `queued`, `not_set_up`, `no_public_address`, `rate_limited` (too much mail lately) or `failed`. */
  mail: "queued" | "not_set_up" | "no_public_address" | "rate_limited" | "failed";
}

export interface InvitationPreview {
  email: string;
  target_type: "organization" | "workspace";
  target_id: string;
  target_name: string;
  organization_name: string;
  role: string;
  invited_by: string | null;
  expires_at: string;
  account_exists: boolean;
}

export interface AcceptedInvitation {
  target_type: "organization" | "workspace";
  target_id: string;
  organization_id: string;
  role: string;
}

export interface IssuedPasswordReset {
  token: string;
  /** `/reset-password#<token>`, to put after the web app's origin (the secret stays in the fragment). */
  path: string;
  expires_at: string;
}

export interface PasswordResetPreview {
  email: string | null;
  display_name: string;
  expires_at: string;
}

export type PersonalAccessToken = Refine<Generated.PersonalAccessToken, {
  /** `system` (administrators only) also allows changes in the System area. */
  scope: "read" | "write" | "admin" | "system" | "mcp";
  /** The workspaces the token is limited to; null means every workspace its owner can open. */
  workspaces?: string[] | null;
}>;

export interface CreatedPersonalToken {
  token: PersonalAccessToken;
  /** The token itself, shown once. */
  secret: string;
}

export interface ArchivePerson {
  name: string;
  email: string | null;
}

export interface ArchiveCounts {
  sources: number;
  folders: number;
  artifacts: number;
  blobs: number;
  memory_cards: number;
  citations: number;
  tasks: number;
  checklist_items: number;
  comments: number;
  lifecycle_events: number;
  omitted_citations: number;
  /** Earlier versions of uploaded files; absent from an archive of format 1. */
  versions?: number;
  /** Saved searches; absent from an archive of format 1. */
  saved_searches?: number;
}

/** Where a background import is (V0.3.20): the stage, how far through the stored files it is, then its report. */
export interface ArchiveImportJob {
  id: string;
  status: "running" | "done" | "failed";
  stage: "checking" | "storing_files" | "writing_records" | "finished";
  progress_current: number;
  progress_total: number;
  report: ArchiveImportReport | null;
  error: string | null;
}

/** What the import shows while it runs: sending the archive, then the server's own stages. */
export interface ArchiveImportProgress {
  stage: "uploading" | ArchiveImportJob["stage"];
  /** Bytes of stored files done, of `total`, in the stage that counts them; 0 and 0 otherwise. */
  current: number;
  total: number;
}

/** The answer to importing a workspace archive, or to checking one first (`dry_run`). */
export interface ArchiveImportReport {
  dry_run: boolean;
  ok: boolean;
  workspace_name: string;
  archive_format_version: number;
  source_version: string;
  exported_at: string;
  counts: ArchiveCounts;
  total_bytes: number;
  people: ArchivePerson[];
  problems: string[];
  warnings: string[];
  widened_citations: number;
  workspace: SharedWorkspace | null;
  /** What is new, the same or different, for an archive that goes into a workspace that is there (V0.12.138). */
  merge?: ArchiveMergeKind[];
}

export interface ArchiveMergeKind {
  kind: "files" | "memory_cards" | "tasks" | "projects";
  new: number;
  same: number;
  changed: number;
  changed_names: string[];
}

/** Where a workspace's CAIRN brief is (V0.9.159). */
export type CairnBriefState = "none" | "preparing" | "ready" | "failed" | "rejected" | "approved";

export interface CairnBriefSection {
  key: string;
  title: string;
  body: string;
  sources: string[];
  /** An administrator changed what CAIRN wrote. */
  edited: boolean;
}

export interface CairnBriefVersion {
  id: string;
  workspace_id: string;
  version: number;
  state: string;
  model: string | null;
  error: string | null;
  created_at: string;
  finished_at: string | null;
  approved_by_name: string | null;
  approved_at: string | null;
  sections: CairnBriefSection[];
}

export interface CairnBriefStatus {
  state: CairnBriefState;
  /** CAIRN waits for an approved brief here: the workspace has a text model and none is approved. */
  required: boolean;
  /** The person may read the sections and sign off. */
  can_sign: boolean;
  approved: CairnBriefVersion | null;
  draft: CairnBriefVersion | null;
  error: string | null;
  /** How much of the workspace changed since the brief in force was approved. Only for people who can sign off. */
  changes_since?: number | null;
  /** Files added and retired since the approval, against the files now; `drifted` from a fifth. Only for people who can sign off. */
  drift?: { added: number; retired: number; files: number; drifted: boolean } | null;
}

/** Where CAIRN's brief is in one workspace, for the administration's Setup section (V0.9.160). The state only, never the text. */
export interface CairnSetupRow {
  organization_id: string;
  organization_name: string;
  workspace_id: string;
  workspace_name: string;
  state: CairnBriefState;
  /** CAIRN waits for a brief in this workspace. */
  required: boolean;
  updated_at: string | null;
  /** Where a refresh is, while a brief is in force. */
  draft_state: CairnBriefState | null;
  /** How much of the workspace changed since the brief in force was approved. */
  changes_since: number | null;
}
