// The RepoMemo API for TypeScript and JavaScript: the public routes, with their types. It needs `fetch` and nothing else.
// Written by scripts/build-api-clients.mjs from docs/api/openapi.json; do not edit. How to use it: docs/API.md.

export type AbilityDraft = { name: string; command: string; description?: string; instructions: string; tools?: Array<string>; inputs?: Array<AbilityInput>; output_template?: string };
export type AbilityInput = { name: string; label: string };
export type AbilityRequest = { expected_version?: number } & AbilityDraft;
export type AcceptedInvitation = { target_type: string; target_id: string; organization_id: string; role: string };
export type AccessPolicyRequest = { policy: string };
export type AddProjectReferenceRequest = { kind: string; target_id: string; note?: string };
export type AddTaskDependencyRequest = { blocker_task_id?: string | null; blocked_task_id?: string | null };
export type AnonymizeRequest = { confirm: string };
export type ApproveRequest = { revision: number; note?: string };
export type ArchiveCounts = { sources: number; folders: number; artifacts: number; blobs: number; memory_cards: number; citations: number; tasks: number; checklist_items: number; comments: number; lifecycle_events: number; omitted_citations: number; versions: number; saved_searches: number; revisions: number; approvals: number; reviews: number; trash_left_out: number; projects: number; milestones: number; labels: number; workflow_states: number; recurring: number; project_updates: number; task_comments: number; dependencies: number };
export type ArchiveEntryView = { name: string; size_bytes: number; opens: boolean };
export type ArchiveImportReport = { dry_run: boolean; ok: boolean; workspace_name: string; archive_format_version: number; source_version: string; exported_at: string; counts: ArchiveCounts; total_bytes: number; people: Array<ArchivePerson>; problems: Array<string>; warnings: Array<string>; widened_citations: number; workspace: SharedWorkspace | null; merge: Array<ArchiveMergeKind> };
export type ArchiveMergeKind = { kind: string; new: number; same: number; changed: number; changed_names: Array<string> };
export type ArchivePerson = { name: string; email: string | null };
export type ArchiveView = { entries: Array<ArchiveEntryView>; total: number };
export type ArchiveWorkspaceRequest = { archived: boolean };
export type ArchiveWorkspaceResponse = { archived_at: string | null };
export type ArtifactComment = { id: string; workspace_id: string; artifact_id: string; author: SharedUser; body: string; created_at: string; updated_at: string };
export type ArtifactDetail = { summary: ArtifactSummary; index_version: number; source_synced_at: string | null; metadata: unknown; content_preview: string | null; content_truncated: boolean; chunks: Array<Chunk> };
export type ArtifactIndexFailure = { artifact_id: string; message: string; attempts: number; failed_at: string };
export type ArtifactKind = { artifact_type: ArtifactType; rule: string | null; set_by: string | null; changeable: boolean };
export type ArtifactLifecycle = { artifact_id: string; workspace_id: string; status: string; owner: SharedUser | null; review_note: string; reviewed_by: SharedUser | null; reviewed_at: string | null; superseded_by_artifact_id: string | null; created_at: string; updated_at: string };
export type ArtifactLifecycleEvent = { id: string; artifact_id: string; actor: SharedUser | null; action: string; detail: string; created_at: string };
export type ArtifactMention = { artifact_id: string; title: string; artifact_type: ArtifactType; path: string; kind: string; label: string };
export type ArtifactMentions = { mentioned_in: Array<ArtifactMention>; mentions: Array<ArtifactMention>; thread: Array<ArtifactMention> };
export type ArtifactSummary = { id: string; workspace_id: string; source_id: string; source_name: string; artifact_type: ArtifactType; title: string; path: string; content_hash: string; mime_type: string | null; language: string | null; size_bytes: number; created_at: string; updated_at: string; indexed_at: string | null };
export type ArtifactType = "file" | "markdown_doc" | "code_file" | "image" | "issue" | "pr" | "decision" | "incident" | "runbook" | "api_spec" | "note" | "repository";
export type ArtifactVersion = { version: number; content_hash: string; size_bytes: number; created_at: string; uploaded_by: string | null; replaced_at: string | null; is_current: boolean };
export type ArtifactVersionText = { version: number; text: string | null; truncated: boolean; note: string | null };
export type AskAnswer = { answer_markdown: string; citations: Array<Citation>; retrieved_context: Array<SearchResult>; confidence: number | null; warnings: Array<string> };
export type AskWorkspaceRequest = { question: string; limit?: number | null };
export type AssignRequest = { kind: string; id: string; reviewer_user_id?: string | null; next_review_at?: string | null };
export type AuditBreak = { id: string; created_at: string; reason: string };
export type AuditVerification = { checked: number; head: string | null; first_break: AuditBreak | null };
export type BackgroundUsage = { organization_name: string; workspace_name: string; kind: string; calls: number; refused: number; tokens: number };
export type BackupCopyRecord = { destination: string; copied_at: string; files: number; bytes: number; linked: number };
export type BackupEncryption = { cipher: string; kdf: string; iterations: number; salt: string; key_check: string; chunk_bytes: number; format: number; files_digest?: string | null; manifest_mac?: string | null };
export type BackupManifest = { name: string; created_at: string; version: string; trigger: string; database_bytes: number; blob_count: number; blob_bytes: number; missing_blobs: number; reused_blobs: number; includes_key: boolean; postgres_schema?: string | null; encryption?: BackupEncryption | null; files: number; bytes: number; copy?: BackupCopyRecord | null; sealed_with?: string | null };
export type BackupStatus = { running: boolean; operation: string | null; started_at: string | null; finished_at: string | null; succeeded: boolean | null; message: string | null };
export type BackupsResponse = { backups: Array<BackupManifest>; status: BackupStatus; directory: string; keep: number; interval_hours: number; disk_free_bytes: number | null; encryption_enabled: boolean; previous_key_set: boolean; copy_directory: string | null };
export type BeginUploadRequest = { filename: string; size_bytes: number; folder_id?: string | null };
export type BoardColumn = { state: WorkflowState; tasks: Array<CollaborationTask>; total: number; next_offset: number | null };
export type Branding = { name: string; description: string; logo: string | null };
export type Branding_sent = { name?: string; description?: string; logo?: string | null };
export type BuildInfo = { version: string; commit: string; built_at: string; image: string };
export type BulkArtifactsRequest = { action: string; artifact_ids: Array<string>; folder_id?: string | null; status?: string | null };
export type BulkArtifactsResponse = { done: Array<string>; failed: Array<BulkFailure> };
export type BulkFailure = { artifact_id: string; message: string };
export type BulkItem = { task_id: string; key: string; title: string; outcome: string; reason: string | null; task: CollaborationTask | null };
export type BulkReadRequest = { files?: Array<string>; memory_cards?: Array<string>; tasks?: Array<string> };
export type BulkReadResponse = { files: Array<ArtifactSummary>; memory_cards: Array<MemoryCardSummary>; tasks: Array<CollaborationTask>; missing: Array<string> };
export type BulkResult = { dry_run: boolean; requested: number; succeeded: number; refused: number; unchanged: number; items: Array<BulkItem> };
export type BulkTaskChanges = { assignee_user_id?: string | null; add_label_ids?: Array<string>; remove_label_ids?: Array<string>; milestone_id?: string | null };
export type BulkTasksRequest = { task_ids: Array<string>; changes: BulkTaskChanges; expected_versions?: Record<string, number>; dry_run?: boolean };
export type CairnAbility = { id: string; scope: string; organization_id: string | null; workspace_id: string | null; name: string; command: string; description: string; enabled: boolean; version: number; instructions: string; tools: Array<string>; inputs: Array<AbilityInput>; output_template: string; updated_at: string; updated_by: string | null; source_playbook_id: string | null };
export type CairnPreferences = { models: Record<string, string>; language: string | null; length: string | null; steps_open: boolean | null; mode: string | null; care: string | null };
export type CairnPreferences_sent = { models?: Record<string, string>; language?: string | null; length?: string | null; steps_open?: boolean | null; mode?: string | null; care?: string | null };
export type ChatDestination = { id: string; workspace_id: string; provider: string; name: string; host: string; digests: Array<string>; enabled: boolean; created_at: string; last_sent_at: string | null; last_error: string | null };
export type Chunk = { id: string; artifact_id: string; workspace_id: string; chunk_index: number; text: string; token_count: number | null; start_line: number | null; end_line: number | null; heading_path: string | null; content_hash: string; embedding_status: string; metadata: unknown };
export type Citation = { artifact_id: string; chunk_id: string | null; title: string; path: string; start_line: number | null; end_line: number | null; confidence: number | null; commit: string | null; last_author: string | null; last_changed_at: string | null; locator: string | null };
export type Citation_sent = { artifact_id: string; chunk_id?: string | null; title: string; path: string; start_line?: number | null; end_line?: number | null; confidence?: number | null; commit?: string | null; last_author?: string | null; last_changed_at?: string | null; locator?: string | null };
export type CitedSource = { state: string; title: string; content_hash: string | null; text: string | null; truncated: boolean; note: string };
export type CleanUpWorkspaceRequest = { confirm_name: string };
export type CodeOwnerMatch = { owner: string; member: SharedUser | null };
export type CollaborationTask = { id: string; workspace_id: string; number: number; key: string; version: number; title: string; description: string; status: string; priority: string; assignee: SharedUser | null; created_by: SharedUser; artifact_id: string | null; project_id: string | null; project_name: string | null; milestone_id: string | null; milestone_name: string | null; parent_task_id: string | null; parent_key: string | null; child_count: number; open_child_count: number; open_blocker_count: number; blocks_count: number; labels: Array<TaskLabelTag>; state_id: string; state_name: string; due_at: string | null; completed_at: string | null; created_at: string; updated_at: string };
export type CompleteRequest = { kind: string; id: string; next_review_at?: string | null };
export type Connection = { direction: string; relation: string; origin: string; kind: string; id: string; title: string };
export type ConnectorAccessCheck = { provider: string; name: string; location: string; open_issues: number; private: boolean; already_connected: boolean; preview: ConnectorPreview };
export type ConnectorHealth = { state: string; summary: string; last_success_at: string | null; last_complete_at: string | null; stale_after_seconds: number; items_kept: number; items_seen_last_sync: number; backlog: boolean; index_failed: number; resume_from: string | null; exclusions: Array<string>; problem: ConnectorProblem | null };
export type ConnectorLinkRequest = { link: string; provider?: string | null; name?: string | null; token?: SecretText_sent | null; approve_sharing?: boolean };
export type ConnectorPreview = { partition: string; copies: Array<string>; not_copied: Array<string>; audience: string; audience_members: number; sharing: string; refusal: string | null };
export type ConnectorProblem = { kind: string; message: string; action: string };
export type ConnectorQuarantine = { reason: string; detail: string; items: number; since: string };
export type ConnectorSource = { id: string; workspace_id: string; name: string; provider: string; location: string; status: string; last_synced_at: string | null; last_error: string | null; last_report: ConnectorSyncReport | null; open_items: number; closed_items: number; has_credential: boolean; active_job: IndexingJobStatus | null; has_webhook: boolean; webhook_last_received_at: string | null; paused_reason: string | null; paused_until: string | null; sharing_approved_by: string | null; sharing_approved_at: string | null; quarantine: ConnectorQuarantine | null; health: ConnectorHealth; created_at: string };
export type ConnectorSyncReport = { items_seen: number; pull_requests_seen: number; added: number; updated: number; unchanged: number; indexed: number; index_failed: number; more_to_fetch: boolean; restricted_skipped: number; removed: number };
export type ConnectorSyncResponse = { connector: ConnectorSource; job: IndexingJobStatus | null };
export type ConnectorTokenRequest = { token: SecretText_sent };
export type ConnectorsResponse = { connectors: Array<ConnectorSource> };
export type CreateChecklistItemRequest = { body: string };
export type CreateFolderRequest = { name: string; parent_id?: string | null };
export type CreateInvitationRequest = { email: string; role: string };
export type CreateMemoryCardBody = { title: string; body_markdown: string; source: string; confidence?: number | null; citations?: Array<Citation_sent> };
export type CreateServiceAccountRequest = { name: string } & ServiceTokenRequest;
export type CreateTextArtifactRequest = { title: string; content: string; language?: string | null; folder_id?: string | null };
export type CreateTokenRequest = { name: string; scope: string; expires_in_days: number; workspace_ids?: Array<string> | null; current_password?: string | null; mfa_code?: string | null };
export type CreatedInvitation = { invitation: Invitation; token: string; path: string; mail: string };
export type CreatedServiceAccount = { user: SharedUser; token: PersonalAccessToken; secret: string };
export type CreatedToken = { token: PersonalAccessToken; secret: string };
export type CrossMemoryCard = { workspace_id: string; workspace_name: string; card: MemoryCardSummary };
export type CrossRecord = { workspace_id: string; workspace_name: string; id: string; title: string; detail: string };
export type CrossSearchResponse = { results: Array<CrossSearchResult>; memory_cards: Array<CrossMemoryCard>; workspaces: Array<CrossSearchWorkspace>; symbols: Array<CrossSymbol>; tasks: Array<CrossRecord>; projects: Array<CrossRecord>; chats: Array<CrossRecord>; not_searched: number };
export type CrossSearchResult = { workspace_id: string; workspace_name: string; result: SearchResult };
export type CrossSearchWorkspace = { workspace_id: string; name: string; result_count: number; by_meaning: boolean; note: string | null };
export type CrossSymbol = { workspace_id: string; workspace_name: string; hit: SymbolSearchResult };
export type CsvImportReport = { dry_run: boolean; committed: boolean; rows: number; valid: number; invalid: number; duplicates: number; created: number; mapping: Record<string, string>; unknown_assignees: Array<string>; items: Array<CsvRowReport>; note: string };
export type CsvRowReport = { row: number; outcome: string; title: string; problems: Array<string>; task_key: string | null };
export type DecisionEntry = { artifact_id: string; title: string; path: string; status: string; decided_on: string | null; deciders: Array<string>; superseded_by: DecisionRef | null; replaces: Array<DecisionRef>; tasks: number; projects: number; cards: number };
export type DecisionRecord = { status: string; decided_on: string | null; deciders: Array<string>; origin: string };
export type DecisionRef = { id: string; title: string };
export type DestinationRequest = { name: string; url: string; digests: Array<string> };
export type DestinationUpdate = { name?: string | null; digests?: Array<string> | null; enabled?: boolean | null };
export type DestinationsResponse = { destinations: Array<ChatDestination>; digests: Array<string>; available: boolean };
export type DiffKind = "same" | "added" | "removed" | "gap";
export type DigestResult = { sent: Array<string> };
export type DigestSettings = { enabled: boolean; made: number; total: number; model: string | null; leaves_the_network: boolean; daily_limit: number };
export type DigestSettingsRequest = { enabled: boolean };
export type DismissRequest = { dismissed: boolean };
export type DocumentPreview = { kind: "text" } & { text: string; truncated: boolean; approximate: boolean } | { kind: "sheets" } & { sheets: Array<SheetPreview>; total_sheets: number } | { kind: "slides" } & { slides: Array<SlidePreview>; total_slides: number } | { kind: "email" } & { subject: string | null; from: string | null; to: Array<string>; cc: Array<string>; date: string | null; body: string; truncated: boolean; attachments: Array<EmailAttachmentInfo> } | { kind: "pdf" } & { page_count: number | null } | { kind: "unavailable" } & { reason: string };
export type EmailAttachmentInfo = { name: string; size_bytes: number };
export type EmbeddingProgress = { configured: boolean; embedded: number; total: number; per_minute: number; stopped: boolean };
export type EndpointCreated = { endpoint: OutboundEndpoint; secret: string };
export type EndpointRequest = { name: string; url: string; events: Array<string> };
export type EndpointUpdate = { name?: string | null; events?: Array<string> | null; enabled?: boolean | null };
export type EndpointsResponse = { endpoints: Array<OutboundEndpoint>; events: Array<string>; available: boolean };
export type EnvironmentFact = { label: string; value: string };
export type FileDigest = { summary: string; key_terms: Array<string>; questions: Array<string>; model: string; made_at: string };
export type FinishUploadRequest = { sha256?: string | null };
export type Folder = { id: string; workspace_id: string; parent_id: string | null; name: string; created_at: string; file_count: number; closed_to_cairn: boolean };
export type FolderCoverage = { source: string; folder: string; file_count: number; pending_count: number; failed_count: number; partial_count: number; words_count: number; meaning_count: number; digest_count: number };
export type FolderMovePreview = { folder_name: string; from_path: string; to_path: string; subfolders: number; files: number; citing_cards: number; citations: number; comments: number; unchanged: boolean; allowed: boolean; refusal: string | null };
export type FollowUpProject = { project_id: string; name: string; status: string };
export type FollowUpRequest = { title?: string | null; description?: string | null; priority?: string | null; assignee_user_id?: string | null; project_id?: string | null; due_at?: string | null; allow_another?: boolean };
export type FollowUpTask = { task_id: string; key: string; title: string; status: string; assignee_name: string | null; project_id: string | null; project_name: string | null; created_at: string };
export type GlossaryEvidence = { kind: string; id: string };
export type GlossaryTerm = { id: string; term: string; synonyms: Array<string>; definition: string; evidence: Array<GlossaryEvidence>; state: string; approved_at: string | null; created_at: string; updated_at: string };
export type GlossaryTermRequest = { term: string; synonyms?: Array<string>; definition?: string };
export type Guardrails = { tools_off: Array<string>; max_changes: number | null; type_to_confirm_from: number | null; closed_folder_ids: Array<string>; secrets_for_cloud: string | null; mask_personal_data: boolean; local_only: boolean; daily_runs_per_person: number | null; daily_tokens_per_person: number | null; tokens_per_chat: number | null; budget_exempt_admins: boolean; monthly_token_budget: number | null; monthly_cost_budget: number | null; at_budget: string | null; strict_citations: boolean; routines_per_person: number | null; routines_per_workspace: number | null; routine_schedules: Array<string> | null; event_routines: boolean | null; retention_trace_days: number | null; retention_chat_days: number | null; retention_memory_days: number | null; mcp_enabled: boolean | null; inbox_enabled: boolean | null; inbox_bound: number | null; personal_memory_enabled: boolean | null; personal_memory_max_entries: number | null };
export type Guardrails_sent = { tools_off?: Array<string>; max_changes?: number | null; type_to_confirm_from?: number | null; closed_folder_ids?: Array<string>; secrets_for_cloud?: string | null; mask_personal_data?: boolean; local_only?: boolean; daily_runs_per_person?: number | null; daily_tokens_per_person?: number | null; tokens_per_chat?: number | null; budget_exempt_admins?: boolean; monthly_token_budget?: number | null; monthly_cost_budget?: number | null; at_budget?: string | null; strict_citations?: boolean; routines_per_person?: number | null; routines_per_workspace?: number | null; routine_schedules?: Array<string> | null; event_routines?: boolean | null; retention_trace_days?: number | null; retention_chat_days?: number | null; retention_memory_days?: number | null; mcp_enabled?: boolean | null; inbox_enabled?: boolean | null; inbox_bound?: number | null; personal_memory_enabled?: boolean | null; personal_memory_max_entries?: number | null };
export type GuestExpiryRequest = { expires_at?: string | null };
export type HealthAction = "supersede" | "needs_review" | "mark_outdated" | "create_task" | "dismiss";
export type HealthActionRequest = { fingerprint: string; action: HealthAction; keep_artifact_id?: string | null };
export type HealthActionResult = { action: HealthAction; updated_artifact_ids: Array<string>; task_id: string | null };
export type HealthDetector = "older_version_active" | "duplicate_content" | "removed_symbol_mentioned" | "outdated_evidence_referenced" | "broken_link" | "index_failed" | "stale_memory_citation" | "unconnected" | "stale_evidence";
export type HealthDetectorStats = { detector: HealthDetector; open_count: number; acted_count: number; dismissed_count: number };
export type HealthEvidence = { artifact_id: string; title: string; start_line: number | null; end_line: number | null; excerpt: string };
export type HealthFile = { artifact_id: string; title: string; path: string; created_at: string };
export type HealthFinding = { fingerprint: string; detector: HealthDetector; severity: HealthSeverity; title: string; detail: string; files: Array<HealthFile>; evidence: Array<HealthEvidence>; keep_artifact_id: string | null; actions: Array<HealthAction> };
export type HealthResponse = { service: string; status: string; authentication: string; setup_required: boolean; read_only?: ReadOnly | null } & BuildInfo;
export type HealthSeverity = "warning" | "info";
export type ImportJobStatus = { id: string; status: string; stage: string; progress_current: number; progress_total: number; report: ArchiveImportReport | null; error: string | null };
export type ImportTasksRequest = { csv: string; mapping?: Record<string, string>; dry_run?: boolean; skip_invalid?: boolean; import_key?: string | null };
export type ImportedApproval = { revision: number; decision: string; person: string; note: string; decided_at: string };
export type IndexExclusionsView = { patterns: Array<string>; changed: number };
export type IndexState = "indexed" | "pending" | "failed";
export type IndexingJobStatus = { id: string; workspace_id: string; source_id: string | null; kind: string; status: string; stage: string; progress_current: number; progress_total: number | null; error_message: string | null; cancel_requested: boolean; created_at: string; updated_at: string; attempts: number; next_attempt_at: string | null; artifact_id: string | null };
export type Invitation = { id: string; email: string; target_type: string; target_id: string; role: string; invited_by: SharedUser | null; created_at: string; expires_at: string };
export type InvitationPreview = { email: string; target_type: string; target_id: string; target_name: string; organization_name: string; role: string; invited_by: string | null; expires_at: string; account_exists: boolean };
export type IssuedPasswordReset = { token: string; path: string; expires_at: string };
export type ItemFollowUps = { artifact_id: string; remote: RemoteItemInfo; tasks: Array<FollowUpTask>; projects: Array<FollowUpProject> };
export type KindRequest = { artifact_types?: Array<ArtifactType>; not_artifact_types?: Array<ArtifactType>; extensions?: Array<string>; not_extensions?: Array<string> };
export type KnowledgeCoverage = { label: string; file_count: number; indexed_count: number; pending_count: number; failed_count: number; passage_count: number; embedded_count: number };
export type KnowledgeEdge = { source: string; target: string; kind: KnowledgeEdgeKind; weight: number; reason?: string | null };
export type KnowledgeEdgeKind = "similar" | "cites" | "links" | "supersedes" | "reference" | "subject" | "version" | "folder";
export type KnowledgeMap = { pipeline: KnowledgePipeline; coverage: Array<KnowledgeCoverage>; nodes: Array<KnowledgeNode>; edges: Array<KnowledgeEdge>; hidden_file_count: number; similarity_available: boolean; folders: Array<FolderCoverage>; skips: Array<SourceSkips> };
export type KnowledgeNode = { id: string; kind: KnowledgeNodeKind; title: string; path: string | null; artifact_type: ArtifactType | null; state: IndexState | null; passage_count: number; embedded_count: number };
export type KnowledgeNodeKind = "file" | "memory";
export type KnowledgePipeline = { file_count: number; indexed_count: number; pending_count: number; failed_count: number; passage_count: number; embedded_count: number | null; embedding_model: string | null };
export type LogCategoryView = { key: string; label: string; level: string };
export type LogFileInfo = { day: string; bytes: number };
export type LogFilesResponse = { files: Array<LogFileInfo>; writing_files: boolean; retention_days: number; console_format: string; effective_filter: string | null; environment_filter: boolean; default_level: string; categories: Array<LogCategoryView> };
export type LogRecord = { sequence: number; timestamp: string; level: string; target: string; category: string; message: string; fields: string };
export type LoginRequest = { email: string; password: string; refresh_token?: string | null; mfa_code?: string | null; time_zone?: string | null };
export type LogoutEverywhereRequest = { revoke_tokens?: boolean };
export type LogsResponse = { capturing: boolean; source: string; records: Array<LogRecord> };
export type MailOutboxEntry = { id: string; to_address: string; subject: string; kind: string; status: string; attempts: number; last_error: string | null; created_at: string; next_attempt_at: string | null; sent_at: string | null };
export type MailOverview = { settings: MailSettingsView; queued_count: number; sent_last_day: number; failed_last_day: number; entries: Array<MailOutboxEntry> };
export type MailSettingsRequest = { enabled: boolean; host: string; port: number; security: string; username?: string; password?: string | null; from_address: string; from_name?: string };
export type MailSettingsView = { configured: boolean; enabled: boolean; host: string; port: number; security: string; username: string; password_set: boolean; from_address: string; from_name: string; updated_at: string | null };
export type MaintenanceReport = { refresh_tokens_purged: number; access_links_purged: number; jobs_pruned: number; blobs_removed: number; blob_bytes_reclaimed: number; previews_removed: number; untracked_files_removed: number; counters_pruned: number; channels_pruned: number; system_events_pruned: number; agent_runs_pruned: number; log_files_removed: number; database: Array<string>; failures: number; failed_steps: Array<string> };
export type MaintenanceStatus = { running: boolean; last_started_at: string | null; last_finished_at: string | null; last_trigger: string | null; last_report: MaintenanceReport | null; next_run_at: string | null };
export type MemoryApprovalDecision = { revision: number; decision: string; user: SharedUser | null; note: string; created_at: string };
export type MemoryApprovalStatus = { revision: number; approved: boolean; approved_by: SharedUser | null; approved_at: string | null; independent_review: boolean; can_approve: boolean; cannot_approve_reason: string | null; history: Array<MemoryApprovalDecision>; imported: Array<ImportedApproval> };
export type MemoryCard = { id: string; workspace_id: string; title: string; body_markdown: string; source: string; confidence: number | null; created_at: string; updated_at: string; metadata: unknown };
export type MemoryCardDetail = { card: MemoryCard; evidence: Array<MemoryEvidence>; review: Array<MemoryReviewReason>; revision: number };
export type MemoryCardSummary = { id: string; workspace_id: string; title: string; body_excerpt: string; source: string; evidence_count: number; created_at: string; updated_at: string; needs_review: boolean };
export type MemoryChange = { kind: string; artifact_id: string | null; title: string; summary: string; comparison: VersionComparison | null; unavailable_reason: string | null };
export type MemoryChanges = { revision: number; changes: Array<MemoryChange> };
export type MemoryEvidence = { link_id: string; target_id: string; target_type: string; artifact_id: string | null; chunk_id: string | null; title: string | null; path: string | null; source_id: string | null; heading_path: string | null; review_status: string | null; start_line: number | null; end_line: number | null; exists: boolean; commit: string | null };
export type MemoryRestoreResult = { card: MemoryCard; revision: number; skipped_citations: Array<MemoryRevisionCitation> };
export type MemoryReviewReason = { kind: string; artifact_id: string | null; title: string | null; detail: string };
export type MemoryRevision = { revision: number; title: string; body_markdown: string; source: string; confidence: number | null; citations: Array<MemoryRevisionCitation>; author: SharedUser | null; author_label: string | null; created_at: string; restored_from: number | null };
export type MemoryRevisionCitation = { target_type: string; target_id: string; title: string; path: string; confidence: number | null; artifact_id: string | null; content_hash: string | null; currency: string; missing_at_save: boolean };
export type MemoryRevisionComparison = { from_revision: number; to_revision: number; from_title: string; to_title: string; body: VersionComparison; citations_added: Array<MemoryRevisionCitation>; citations_removed: Array<MemoryRevisionCitation> };
export type MergeTaskLabelRequest = { into_label_id: string };
export type Milestone = { id: string; project_id: string; workspace_id: string; name: string; description: string; due_date: string | null; completion_rule: string; completed: boolean; completed_at: string | null; task_count: number; done_count: number; remaining_count: number; overdue_task_count: number; overdue: boolean; explanation: string; created_at: string; updated_at: string };
export type MilestoneBrief = { id: string; name: string; due_date: string | null; completed: boolean; overdue: boolean; done_count: number; task_count: number };
export type MoveArtifactRequest = { folder_id?: string | null };
export type MoveFolderRequest = { parent_id?: string | null };
export type MoveTaskRequest = { state_id: string; expected_version?: number | null };
export type MyWork = { tasks: Array<CollaborationTask>; reviews: Array<MyWorkReview>; mentions: Array<SharedNotification>; overdue_task_count: number; total_count: number };
export type MyWorkReview = { kind: string; workspace_id: string; workspace_name: string; artifact_id: string; title: string; reason: string; since: string };
export type NameInFiles = { name: string; files: Array<NamedFile> };
export type NamedFile = { artifact_id: string; title: string; artifact_type: string };
export type NewSearchCheck = { query: string; artifact_id: string };
export type NewSearchPin = { query: string; artifact_id?: string | null; memory_card_id?: string | null };
export type NotificationPreference = { kind: string; label: string; channel: string };
export type OffboardRequest = { transfer_to?: string | null };
export type OnboardingStep = { id: string; title: string; detail: string; done: boolean };
export type Organization = { id: string; name: string; role: OrganizationRole; created_at: string; updated_at: string; description: string | null; icon: string | null; guest: boolean };
export type OrganizationCairnPolicy = { enabled_model_ids: Array<string>; default_model_id: string | null; agent_mode: string; model_roles: Record<string, Array<string>>; guardrails: Guardrails; instructions: string; knowledge_workspace_id: string | null; preference_defaults: CairnPreferences; welcome: Welcome };
export type OrganizationCairnSettings = { organization_id: string; version: number; updated_at: string | null; updated_by: string | null } & OrganizationCairnPolicy;
export type OrganizationMember = { user: SharedUser; role: OrganizationRole; joined_at: string };
export type OrganizationOverviewResponse = { organization_id: string; member_count: number; workspace_count: number; artifact_count: number; memory_card_count: number; active_task_count: number; activity_by_day: Array<WorkspaceMetricBreakdown>; workspaces: Array<OrganizationOverviewWorkspace> };
export type OrganizationOverviewWorkspace = { workspace_id: string; name: string; artifact_count: number; memory_card_count: number; active_task_count: number; activity_count: number | null };
export type OrganizationRole = "owner" | "admin" | "member";
export type OrganizationTemplateVersion = { version: number; saved_by: SharedUser | null; saved_at: string; note: string; definition: string };
export type OrganizationTemplateView = { id: string; name: string; summary: string; version: number; saved_by: SharedUser | null; saved_at: string; note: string; versions: number };
export type OutboundDelivery = { id: string; event_id: string; event_type: string; status: string; attempts: number; next_attempt_at: string | null; last_status_code: number | null; last_error: string | null; created_at: string; delivered_at: string | null };
export type OutboundEndpoint = { id: string; workspace_id: string; name: string; url: string; events: Array<string>; enabled: boolean; created_at: string; updated_at: string; last_delivered_at: string | null };
export type OwnKeyConnection = { id: string; name: string; has_own_key: boolean };
export type OwnKeyRequest = { api_key: string };
export type OwnKeys = { allowed: boolean; connections: Array<OwnKeyConnection> };
export type PersonalAccessToken = { id: string; name: string; prefix: string; scope: string; created_at: string; expires_at: string; last_used_at: string | null; workspaces: Array<string> | null };
export type Policy = { independent_review: boolean };
export type Project = { id: string; workspace_id: string; name: string; goal: string; status: string; owner: SharedUser | null; created_by: SharedUser | null; target_date: string | null; task_count: number; open_task_count: number; health: string | null; health_updated_at: string | null; archived_at: string | null; created_at: string; updated_at: string };
export type ProjectBrief = { project: Project; references: Array<ProjectReference> };
export type ProjectReference = { id: string; project_id: string; kind: string; target_id: string; title: string | null; available: boolean; note: string; added_by: SharedUser | null; created_at: string };
export type ProjectSnapshot = { task_count: number; done_count: number; open_count: number; blocked_count: number; overdue_count: number; milestones: Array<MilestoneBrief> };
export type ProjectUpdate = { id: string; project_id: string; workspace_id: string; author: SharedUser | null; health: string; summary: string; reason: string; snapshot: ProjectSnapshot; changes: Array<string>; links: Array<ProjectUpdateLink>; created_at: string; retracted_at: string | null; retracted_by: SharedUser | null };
export type ProjectUpdateDraft = { snapshot: ProjectSnapshot; open_blockers: Array<TaskSummary>; previous: ProjectUpdate | null; note: string };
export type ProjectUpdateLink = { kind: string; target_id: string; label: string; title: string | null; available: boolean };
export type PublicPreview = { status: string; version: number; served: boolean; title: string | null; body_markdown: string | null; cache_seconds: number };
export type Publication = { id: string; workspace_id: string; slug: string; title: string; snapshot_hash: string; status: string; version: number; source_artifact_id: string | null; published_at: string; updated_at: string };
export type PublicationView = { original: string } & Publication;
export type PublishRequest = { review_token: string; title?: string | null };
export type QueryArtifactsRequest = { query?: string; artifact_types?: Array<ArtifactType>; languages?: Array<string>; source_ids?: Array<string>; indexed?: boolean | null; folder_id?: string | null; top_level?: boolean; label_id?: string | null; ledger_only?: boolean; kinds?: Array<KindRequest>; sort?: string | null; descending?: boolean };
export type ReadOnly = { reason: string; until: string | null };
export type ReadOnlyRequest = { on: boolean; reason?: string; until?: string | null };
export type ReadOnlyState = { read_only: ReadOnly | null };
export type ReadPassage = { id: string; heading: string | null; start_line: number | null; end_line: number | null; text: string };
export type ReadinessResponse = { status: string; database: string; problems?: Array<string> };
export type RecurringDetail = { recurring: RecurringTask; occurrences: Array<RecurringOccurrence> };
export type RecurringOccurrence = { occurrence_date: string; outcome: string; task_id: string | null; task_key: string | null; task_title: string | null; task_status: string | null };
export type RecurringSchedule = { kind: string; interval: number; weekday: number | null; day_of_month: number | null; start_date: string };
export type RecurringSchedule_sent = { kind: string; interval: number; weekday?: number | null; day_of_month?: number | null; start_date: string };
export type RecurringTask = { id: string; workspace_id: string; title: string; description: string; priority: string; assignee: SharedUser | null; project_id: string | null; due_after_days: number | null; schedule: RecurringSchedule; missed_policy: string; status: string; processed_through: string; next_occurrences: Array<string>; occurrences_made: number; created_by: SharedUser | null; created_at: string; updated_at: string; stopped_at: string | null };
export type RefreshRequest = { refresh_token?: string };
export type RelatedItem = { kind: string; id: string; title: string; reason: string };
export type RemoteItemInfo = { provider: string; source_id: string; source_name: string; state: string; url: string | null; synced_at: string; owner: string };
export type RenderStatusResponse = { state: string; message: string | null };
export type RepoAccessCheck = { root_path: string; remote: boolean; name: string; commit: RepoCommit; tracked_files: number; indexable_files: number; already_connected: boolean; folder: boolean; is_git: boolean; git_roots: Array<string> };
export type RepoCommit = { sha: string; summary: string; author_name: string; committed_at: string; branch: string | null };
export type RepoDetail = { repository: RepoSource; overview: RepoOverview | null; summary: RepoSummary | null };
export type RepoFile = { path: string; artifact_id: string; artifact_type: ArtifactType; language: string | null; size_bytes: number; indexed: boolean; index_failure: string | null; commit_sha: string; last_author: string | null; last_changed_at: string | null; last_change_commit: string | null };
export type RepoFileAtCommit = { artifact_id: string; path: string; commit: string; summary: string; author_name: string; committed_at: string; current_commit: string | null; text: string };
export type RepoFolderShare = { path: string; files: number };
export type RepoKeyFile = { path: string; artifact_id: string; role: string };
export type RepoLanguageShare = { language: string; files: number; bytes: number };
export type RepoOverview = { commit: RepoCommit; generated_at: string; file_count: number; total_bytes: number; languages: Array<RepoLanguageShare>; folders: Array<RepoFolderShare>; key_files: Array<RepoKeyFile>; readme_excerpt: string | null; recent_commits: Array<RepoCommit>; stack: RepoStack | null };
export type RepoSettings = { branch: string | null; include: Array<string>; exclude: Array<string>; force?: Array<string> };
export type RepoSkipCount = { reason: string; count: number; examples: Array<string> };
export type RepoSource = { id: string; workspace_id: string; name: string; root_path: string; remote: boolean; folder: boolean; has_credential: boolean; has_webhook: boolean; webhook_last_received_at: string | null; settings: RepoSettings; status: string; last_synced_commit: RepoCommit | null; last_synced_at: string | null; last_error: string | null; last_report: RepoSyncReport | null; file_count: number; indexed_file_count: number; active_job: IndexingJobStatus | null; overview_artifact_id: string | null; created_at: string };
export type RepoStack = { kind: string; summary: string; technologies: Array<RepoTechnology> };
export type RepoSummary = { summary_markdown: string; citations: Array<Citation>; warnings: Array<string>; provider_name: string; commit_sha: string; generated_at: string };
export type RepoSyncReport = { commit_sha: string; files_in_tree: number; added: number; updated: number; renamed: number; removed: number; restored: number; unchanged: number; skipped: number; skipped_by_reason: Array<RepoSkipCount>; indexed: number; index_failed: number; cancelled: boolean; nothing_changed: boolean };
export type RepoTechnology = { name: string; category: string };
export type RepositoriesResponse = { repositories: Array<RepoSource> };
export type RepositoryDeployKeyRequest = { deploy_key: SecretText; host_key?: string | null };
export type RepositoryDetailResponse = { ai_available: boolean } & RepoDetail;
export type RepositoryLinkRequest = { link: string; folder?: boolean; name?: string | null; branch?: string | null; include?: Array<string>; exclude?: Array<string>; token?: SecretText | null; token_username?: string | null; deploy_key?: SecretText | null; host_key?: string | null };
export type RepositorySyncResponse = { repository: RepoSource; job: IndexingJobStatus | null };
export type RepositoryTokenRequest = { token: SecretText; username?: string | null };
export type ResendAnswer_webhooks = { queued: boolean; note: string; delivery: WebhookDelivery };
export type ResolveFeedback = { resolution: string; target_id?: string | null; note?: string };
export type RestoreRequest = { environment: string; database_url?: string | null };
export type RetrievalFacetsResponse = { artifact_types: Array<ArtifactType>; languages: Array<string>; sources: Array<RetrievalSourceFacet> };
export type RetrievalSourceFacet = { id: string; name: string };
export type ReviewAssignmentView = { kind: string; item_id: string; reviewer: SharedUser | null; reviewer_departed: boolean; reviewer_label: string | null; next_review_at: string | null; last_reviewed_at: string | null; overdue: boolean };
export type ReviewItem = { kind: ReviewItemKind; id: string; title: string; reason: string; detail: string; artifact_id: string | null; since: string | null; resolver: ReviewResolver; snoozed_until: string | null; cause: string; reviewer: SharedUser | null; reviewer_departed: boolean; next_review_at: string | null; overdue: boolean };
export type ReviewItemKind = "evidence" | "memory_card" | "health_finding" | "upkeep";
export type ReviewQueue = { items: Array<ReviewItem>; evidence_count: number; memory_card_count: number; finding_count: number; snoozed: Array<ReviewItem>; overdue_count: number };
export type ReviewRequestBody = { user_id: string; note?: string };
export type ReviewResolver = "writer" | "admin";
export type SaveArtifactCommentRequest = { body: string };
export type SaveArtifactLifecycleRequest = { status: string; owner_user_id?: string | null; review_note?: string; superseded_by_artifact_id?: string | null };
export type SaveCollaborationTaskRequest = { title: string; description?: string; status?: string; state_id?: string | null; priority?: string; assignee_user_id?: string | null; artifact_id?: string | null; project_id?: string | null; milestone_id?: string | null; parent_task_id?: string | null; expected_version?: number | null; references?: Array<TaskReferenceInput>; due_at?: string | null };
export type SaveMilestoneRequest = { name: string; description?: string; due_date?: string | null; completion_rule?: string | null };
export type SaveOrganizationTemplate = { definition: string; note?: string };
export type SaveProjectRequest = { name: string; goal?: string; status?: string | null; owner_user_id?: string | null; target_date?: string | null };
export type SaveProjectUpdateRequest = { health: string; summary: string; reason: string; milestone_ids?: Array<string>; task_ids?: Array<string>; evidence_ids?: Array<string>; memory_card_ids?: Array<string> };
export type SaveRecurringTaskRequest = { title: string; description?: string; priority?: string | null; assignee_user_id?: string | null; project_id?: string | null; due_after_days?: number | null; schedule: RecurringSchedule_sent; missed_policy?: string | null; paused?: boolean };
export type SaveSearchRequest = { name: string; query: string; artifact_types?: Array<ArtifactType>; languages?: Array<string>; source_ids?: Array<string>; result_limit?: number | null };
export type SaveTaskCommentRequest = { body: string };
export type SaveTaskLabelRequest = { name: string; color?: string | null };
export type SaveTaskViewRequest = { name: string; query?: TaskQuery_sent };
export type SaveWorkflowStateRequest = { name: string; category: string };
export type SavedSearch = { id: string; workspace_id: string; name: string; query: string; artifact_types: Array<ArtifactType>; languages: Array<string>; source_ids: Array<string>; result_limit: number; shared: boolean; created_by: SharedUser; created_at: string; updated_at: string };
export type SearchAlertRequest = { on: boolean };
export type SearchAllRequest = { query: string; workspace_ids?: Array<string>; lifecycle_statuses?: Array<string>; artifact_types?: Array<ArtifactType>; languages?: Array<string>; modified_after?: string | null; modified_before?: string | null; memory_cards?: boolean | null; limit?: number | null };
export type SearchCheck = { id: string; query: string; artifact_id: string; artifact_title: string; place: number | null; checked_at: string | null };
export type SearchCopy = { artifact_id: string; title: string; path: string };
export type SearchCounts = { types: Record<string, number>; languages: Record<string, number>; sources: Record<string, number> };
export type SearchFeedback = { id: string; kind: string; query: string; artifact_id: string | null; artifact_title: string | null; note: string; status: string; asked_by: SharedUser | null; created_at: string; resolution_kind: string | null; resolution_id: string | null; resolution_title: string | null; resolved_by: SharedUser | null; resolved_note: string; resolved_at: string | null; expires_at: string };
export type SearchGap = { query: string; searches: number; people: number };
export type SearchHealth = { gaps: Array<SearchGap>; weeks: Array<SearchWeek> };
export type SearchHistory = { recent: Array<string>; frequent: Array<string> };
export type SearchLanguageView = { available: Array<string>; language: string };
export type SearchMemoryCardsRequest = { query: string };
export type SearchObstacles = { filters: Array<string>; words: Array<string> };
export type SearchPin = { id: string; query: string; artifact_id: string | null; memory_card_id: string | null; title: string; opened: number };
export type SearchReading = { words: Array<string>; phrases: Array<string>; left_out: Array<string>; with_other_names: string | null; languages: Array<string> };
export type SearchResult = { artifact_id: string; chunk_id: string; status: string | null; title: string; path: string; artifact_type: ArtifactType; language: string | null; snippet: string; start_line: number | null; end_line: number | null; score: number; source_name: string; match_kind: string; commit: string | null; last_author: string | null; last_changed_at: string | null; locator: string | null; more_in_file: number; copies: Array<SearchCopy>; reasons: Array<string> };
export type SearchSuggestion = { did_you_mean: string | null };
export type SearchWeek = { week: string; searches: number; empty: number };
export type SearchWorkspaceRequest = { query: string; artifact_types?: Array<ArtifactType>; languages?: Array<string>; source_ids?: Array<string>; limit?: number | null; lifecycle_statuses?: Array<string>; folder_id?: string | null; modified_after?: string | null; modified_before?: string | null; author?: string | null; document_after?: string | null; document_before?: string | null; label_id?: string | null; name?: string | null; has?: string | null; artifact_id?: string | null; exact?: boolean; typing?: boolean; sort?: string | null; remember?: boolean; similar?: boolean; except_artifact_id?: string | null };
export type SecretResponse = { secret: string };
export type SecretText = string;
export type SecretText_sent = string;
export type ServiceTokenRequest = { scope: string; expires_in_days: number };
export type SetArtifactKindRequest = { kind: string };
export type SetDecisionRequest = { status: string; decided_on?: string | null; deciders?: Array<string>; superseded_by_artifact_id?: string | null };
export type SetNotificationPreference = { kind: string; channel: string };
export type SetTaskLabelsRequest = { label_ids: Array<string> };
export type SetTaskWatchRequest = { mode: string };
export type SetViewSharingRequest = { shared: boolean };
export type SettingKind = "boolean" | "integer" | "choice";
export type SettingOption = { value: string; label: string };
export type SettingView = { key: string; group: string; label: string; description: string; kind: SettingKind; min: number; max: number; unit: string; options: Array<SettingOption>; value: unknown; default_value: unknown; overridden: boolean; source: string; variable: string | null; variable_set: boolean; updated_at: string | null; updated_by: string | null };
export type SettingsRequest = { enabled_model_ids?: Array<string>; default_model_id?: string | null; agent_mode?: string | null; model_roles?: Record<string, Array<string>>; guardrails?: Guardrails_sent; instructions?: string; knowledge_workspace_id?: string | null; preference_defaults?: CairnPreferences_sent; welcome?: Welcome_sent; expected_version: number };
export type SettingsResponse = { settings: Array<SettingView>; environment: Array<EnvironmentFact> };
export type ShareSavedSearchRequest = { shared: boolean };
export type SharedArtifactSummary = { folder_id: string | null; repository_id?: string | null } & ArtifactSummary;
export type SharedNotification = { id: string; workspace_id: string | null; notification_type: string; title: string; body: string; href: string; read_at: string | null; created_at: string };
export type SharedUser = { id: string; display_name: string; email: string | null };
export type SharedWorkspace = { workspace: Workspace; organization_id: string; role: WorkspaceRole };
export type SheetPreview = { name: string; rows: Array<Array<string>>; total_rows: number; total_columns: number };
export type SlidePreview = { number: number; title: string | null; text: Array<string>; notes: string | null };
export type SlowStatement = { sql: string; count: number; total_ms: number; longest_ms: number; plan: Array<string> };
export type SnapshotPreview = { title: string; body_markdown: string; removed: Array<string>; review_token: string };
export type SnoozeRequest = { kind: string; id: string; until: string };
export type SourceSkips = { source: string; skipped: number; reasons: Array<RepoSkipCount> };
export type StopEmbeddingRequest = { stopped: boolean };
export type SubmitFeedback = { kind: string; query: string; artifact_id?: string | null; note?: string };
export type Symbol = { id: string; artifact_id: string; workspace_id: string; kind: SymbolKind; name: string; signature: string | null; start_line: number | null; end_line: number | null; metadata: unknown };
export type SymbolKind = "function" | "class" | "method" | "interface" | "enum" | "route" | "endpoint" | "config" | "test" | "constant" | "variable" | "field" | "property" | "type_alias";
export type SymbolSearchResult = { symbol: Symbol; title: string; path: string; language: string | null; source_name: string };
export type SymbolUsage = { artifact_id: string; title: string; path: string; places: number; lines: Array<SymbolUsageLine> };
export type SymbolUsageLine = { line: number; text: string };
export type SystemAdminRequest = { enabled: boolean };
export type SystemAuditEvent = { id: string; created_at: string; actor: SharedUser | null; action: string; detail: string; prev_hash: string | null; hash: string | null };
export type SystemJob = { workspace_name: string | null; retryable: boolean; advice: string | null } & IndexingJobStatus;
export type SystemUser = { id: string; email: string; display_name: string; created_at: string; last_connected_at: string | null; is_system_admin: boolean; is_app_admin: boolean; is_cairn_admin: boolean; deactivated_at: string | null; anonymized_at: string | null; organization_count: number; workspace_count: number; active_sessions: number; two_step: boolean; workspaces: Array<SystemUserWorkspace>; organizations: Array<SystemUserOrganization> };
export type SystemUserOrganization = { organization_id: string; name: string; role: string };
export type SystemUserWorkspace = { workspace_id: string; name: string; role: string; organization_id: string | null; organization_name: string | null };
export type TableRowsView = { sheets: Array<string>; columns: Array<string>; rows: Array<Array<string>>; total: number };
export type TaskBoard = { columns: Array<BoardColumn>; total: number };
export type TaskChecklistItem = { id: string; task_id: string; workspace_id: string; body: string; position: number; completed_at: string | null; completed_by: SharedUser | null; created_by: SharedUser; created_at: string; updated_at: string };
export type TaskComment = { id: string; task_id: string; workspace_id: string; author: SharedUser | null; body: string; created_at: string; updated_at: string };
export type TaskDependencies = { blocked_by: Array<TaskDependency>; blocks: Array<TaskDependency>; explanation: string | null };
export type TaskDependency = { id: string; blocker: TaskSummary; blocked: TaskSummary; created_by: SharedUser | null; created_at: string };
export type TaskDetail = { task: CollaborationTask; checklist: Array<TaskChecklistItem>; path: string; watch: string; comment_count: number; references: Array<TaskReference>; children: Array<CollaborationTask>; dependencies: TaskDependencies };
export type TaskLabel = { id: string; workspace_id: string; name: string; color: string; background_color: string; text_color: string; task_count: number; created_at: string; updated_at: string };
export type TaskLabelTag = { id: string; name: string; color: string; background_color: string; text_color: string };
export type TaskPage = { tasks: Array<CollaborationTask>; total: number; limit: number; offset: number; next_offset: number | null };
export type TaskQuery = { project_id: string | null; milestone_id: string | null; assignee: string | null; priority: Array<string>; status: Array<string>; label_id: string | null; due_before: string | null; due_after: string | null; overdue: boolean; state_id: string | null; q: string | null; sort: string | null };
export type TaskQuery_sent = { project_id?: string | null; milestone_id?: string | null; assignee?: string | null; priority?: Array<string>; status?: Array<string>; label_id?: string | null; due_before?: string | null; due_after?: string | null; overdue?: boolean; state_id?: string | null; q?: string | null; sort?: string | null };
export type TaskReference = { id: string; task_id: string; kind: string; target_id: string; title: string | null; available: boolean; note: string; added_by: SharedUser | null; remote: RemoteItemInfo | null; created_at: string };
export type TaskReferenceInput = { kind: string; target_id: string; note?: string };
export type TaskSummary = { id: string; key: string; title: string; status: string };
export type TaskView = { id: string; workspace_id: string; name: string; query: TaskQuery; shared: boolean; owner: SharedUser; created_at: string; updated_at: string };
export type TaskWatch = { mode: string };
export type TemplateAssistant = { order: Array<string>; suggestions: Array<string>; phrases: Array<TemplatePhrase>; focus: string | null };
export type TemplateBoost = { artifact_type: string | null; document_kind: string | null; path: string | null; label: string | null; factor: number };
export type TemplateDetail = { template: TemplateSummary; sections: TemplateSections; labels: TemplateLabels; overview: TemplateOverview; evidence: TemplateEvidence; assistant: TemplateAssistant; retrieval: TemplateRetrieval; ranking: TemplateRanking; health: TemplateHealth; review: TemplateReview; map: TemplateMap; repositories: TemplateRepositories };
export type TemplateEvidence = { default_view: string; types_first: Array<string> };
export type TemplateHealth = { detectors: Array<string>; stale_after_days: number | null };
export type TemplateLabels = { sections: Record<string, string>; artifact_types: Record<string, string> };
export type TemplateMap = { coverage_first: Array<string>; relations_first: Array<string> };
export type TemplateOverview = { cards: Array<string>; headline: string | null };
export type TemplatePhrase = { phrase: string; capability: string };
export type TemplateRanking = { verified: number; boosts: Array<TemplateBoost>; recency: TemplateRecency | null };
export type TemplateRecency = { half_life_days: number; max_factor: number };
export type TemplateRepositories = { include: Array<string>; exclude: Array<string> };
export type TemplateRetrieval = { type_chips: Array<string> };
export type TemplateReview = { order: Array<string> };
export type TemplateSections = { primary: Array<string>; more: Array<string>; landing: string };
export type TemplateSummary = { id: string; version: number; name: string; summary: string; icon: string; custom: boolean };
export type TestMailRequest = { to?: string | null };
export type TestQueued = { event_id: string };
export type TestResult = { delivered: boolean; error: string | null };
export type TextRecognitionView = { available: Array<string>; languages: Array<string> };
export type ToggleChecklistItemRequest = { completed: boolean };
export type TokenBody = { token: string };
export type TokenResponse = { access_token: string; refresh_token: string; token_type: string; expires_in: number; user: SharedUser };
export type TokenWorkspacesRequest = { workspace_ids: Array<string> };
export type TransferOwnershipRequest = { user_id: string };
export type TrashItem = { id: string; kind: string; title: string; deleted_by: SharedUser | null; deleted_at: string; expires_at: string };
export type TrashRestoreResult = { kind: string; item_id: string; title: string; skipped_citations: number; widened_citations: number };
export type TypedLinkRequest = { from_kind: string; from_id: string; to_kind: string; to_id: string; relation: string };
export type UpdateArtifactRequest = { title: string };
export type UpdateIndexExclusionsRequest = { patterns: Array<string> };
export type UpdateMemoryCardBody = { title: string; body_markdown: string; source: string; confidence?: number | null; citations?: Array<Citation_sent> | null; expected_revision?: number | null };
export type UpdateOrganizationRequest = { name: string; description?: string | null; icon?: string | null };
export type UpdateProfileRequest = { display_name?: string | null; time_zone?: string | null };
export type UpdateRepositoryRequest = { name?: string | null; branch?: string | null; include?: Array<string>; exclude?: Array<string>; force?: Array<string> | null };
export type UpdateSearchLanguageRequest = { language: string };
export type UpdateTextRecognitionRequest = { languages: Array<string> };
export type UpdateWorkspaceColorRequest = { color?: string | null };
export type UpdateWorkspaceIconRequest = { icon?: string | null };
export type UpdateWorkspaceRequest = { name: string };
export type UpdateWorkspaceTemplateRequest = { template_id?: string | null; overrides?: unknown };
export type UploadProgress = { id: string; size_bytes: number; received_bytes: number; part_max_bytes: number };
export type UpsertOrganizationMemberRequest = { email: string; role: OrganizationRole };
export type UpsertWorkspaceMemberRequest = { email: string; role: WorkspaceRole };
export type UsageRow = { organization: string; workspace: string; model: string; people: number; withheld: boolean; runs: number | null; tokens: number | null; cost_micros: number | null; unpriced: number | null; failures: number | null; fallbacks: number | null; corrected: number | null; average_steps: number | null; average_seconds: number | null };
export type UsageView = { days: number; rows: Array<UsageRow>; total: UsageRow; background: Array<BackgroundUsage> };
export type UserProfileResponse = { user: SharedUser; email_verified: boolean; verification_required: boolean; created_at: string; updated_at: string; last_connected_at: string | null; time_zone: string | null; workspace_count: number; recent_activity_count: number; activity_by_day: Array<WorkspaceMetricBreakdown> };
export type VersionComparison = { from_version: number; to_version: number; lines: Array<VersionDiffLine>; added: number; removed: number; truncated: boolean; note: string | null };
export type VersionDiffLine = { kind: DiffKind; text: string; old_line: number | null; new_line: number | null };
export type WebhookCreated = { secret: string; path: string; url: string | null };
export type WebhookDelivery = { id: string; received_at: string; sender: string; event: string; delivery_id: string; outcome: string; reason: string; resent_at: string | null };
export type Welcome = { greeting: string; questions: Array<string> };
export type Welcome_sent = { greeting?: string; questions?: Array<string> };
export type WorkflowState = { id: string; workspace_id: string; name: string; category: string; builtin: boolean; position: number; task_count: number };
export type Workspace = { id: string; name: string; created_at: string; updated_at: string; settings: unknown };
export type WorkspaceActivityCalendarResponse = { total_activity_count: number; activity_by_day: Array<WorkspaceMetricBreakdown> };
export type WorkspaceActivityEvent = { id: string; workspace_id: string; actor: SharedUser | null; action: string; subject_type: string; subject_id: string | null; summary: string; created_at: string };
export type WorkspaceCapabilities = { role: WorkspaceRole; can_read: boolean; can_write_content: boolean; can_delete_content: boolean; can_manage_members: boolean; can_assign_admin: boolean; can_manage_workspace: boolean; can_generate_ai_overview: boolean; can_create_tasks: boolean; can_comment: boolean; can_moderate_comments: boolean; can_inspect_index: boolean; can_use_ai: boolean };
export type WorkspaceChange = { kind: string; id: string; removed: boolean; changed_at: string };
export type WorkspaceChanges = { changes: Array<WorkspaceChange>; cursor: string | null; more: boolean };
export type WorkspaceColorResponse = { color: string | null };
export type WorkspaceHealth = { findings: Array<HealthFinding>; detectors: Array<HealthDetectorStats>; checked_file_count: number; similarity_available: boolean };
export type WorkspaceIconResponse = { icon: string | null };
export type WorkspaceMember = { user: SharedUser; role: WorkspaceRole; joined_at: string; updated_at: string };
export type WorkspaceMetricBreakdown = { label: string; value: number };
export type WorkspaceMetricsResponse = { workspace_id: string; generated_at: string; source_count: number; member_count: number; artifact_count: number; indexed_artifact_count: number; pending_artifact_count: number; total_artifact_bytes: number; indexed_artifact_bytes: number; pending_artifact_bytes: number; chunk_count: number; embedded_chunk_count: number | null; symbol_count: number; memory_card_count: number; open_task_count: number; in_progress_task_count: number; blocked_task_count: number; completed_task_count: number; overdue_task_count: number; comment_count: number; recent_activity_count: number; artifacts_created_last_7_days: number; artifacts_updated_last_7_days: number; repository_count: number; repositories_in_sync: number; reviewed_last_90_days: number; needing_review_files: number; needing_review_cards: number; duplicate_file_count: number; activity_actions: Array<WorkspaceMetricBreakdown>; activity_by_day: Array<WorkspaceMetricBreakdown>; member_roles: Array<WorkspaceMetricBreakdown>; artifact_types: Array<WorkspaceMetricBreakdown>; artifact_bytes_by_type: Array<WorkspaceMetricBreakdown>; storage_by_use: Array<WorkspaceMetricBreakdown>; languages: Array<WorkspaceMetricBreakdown> };
export type WorkspaceOnboarding = { steps: Array<OnboardingStep>; done_count: number; total_count: number; dismissed: boolean; template_name: string };
export type WorkspaceOverview = { workspace_id: string; source_count: number; artifact_count: number; chunk_count: number; symbol_count: number; memory_card_count: number };
export type WorkspaceRole = "owner" | "admin" | "member" | "viewer";
export type WorkspaceTemplateView = { template: TemplateSummary; source: string; reason: string | null; chosen_id: string | null; overrides: unknown; sections: TemplateSections; labels: TemplateLabels; overview: TemplateOverview; evidence: TemplateEvidence; assistant: TemplateAssistant; retrieval: TemplateRetrieval; ranking: TemplateRanking; health: TemplateHealth; review: TemplateReview; map: TemplateMap; repositories: TemplateRepositories };

/** What each route takes and answers, by its name in the OpenAPI file. */
export interface Operations {
  /** Joins the invitation's organization or workspace as the signed-in user, whose email must be the invited one. `POST /v1/invitations/accept` */
  accept_invitation: { input: { body: TokenBody; headers?: Record<string, string> }; answer: AcceptedInvitation };
  /** Add project reference. `POST /v1/projects/{project_id}/references` */
  add_project_reference: { input: { project_id: string; body: AddProjectReferenceRequest; idempotency_key?: string; headers?: Record<string, string> }; answer: ProjectReference };
  /** Keeps a question, and answers with all of them. `POST /v1/workspaces/{workspace_id}/search-checks` */
  add_search_check: { input: { workspace_id: string; body: NewSearchCheck; headers?: Record<string, string> }; answer: Array<SearchCheck> };
  /** Add search pin. `POST /v1/workspaces/{workspace_id}/search-pins` */
  add_search_pin: { input: { workspace_id: string; body: NewSearchPin; headers?: Record<string, string> }; answer: void };
  /** Add task comment. `POST /v1/tasks/{task_id}/comments` */
  add_task_comment: { input: { task_id: string; body: SaveTaskCommentRequest; idempotency_key?: string; headers?: Record<string, string> }; answer: TaskComment };
  /** Add task dependency. `POST /v1/tasks/{task_id}/dependencies` */
  add_task_dependency: { input: { task_id: string; body: AddTaskDependencyRequest; idempotency_key?: string; headers?: Record<string, string> }; answer: TaskDependency };
  /** Add task reference. `POST /v1/tasks/{task_id}/references` */
  add_task_reference: { input: { task_id: string; body: TaskReferenceInput; idempotency_key?: string; headers?: Record<string, string> }; answer: TaskReference };
  /** States a typed link between two files or memory cards of the workspace (V0.11.296). `POST /v1/workspaces/{workspace_id}/typed-links` */
  add_typed_link: { input: { workspace_id: string; body: TypedLinkRequest; idempotency_key?: string; headers?: Record<string, string> }; answer: Array<Connection> };
  /** A system administrator removes someone's second factor (a lost device with no recovery code left) and ends their sessions. `POST /v1/system/users/{user_id}/mfa-reset` */
  admin_reset: { input: { user_id: string; headers?: Record<string, string> }; answer: void };
  /** An administrator ends any token; the owner is told nothing is wrong with their account, the audit trail records it. `DELETE /v1/system/tokens/{token_id}` */
  admin_revoke_token: { input: { token_id: string; headers?: Record<string, string> }; answer: void };
  /** Removes the personal data of a deactivated account for good: its address, name, password, picture, memberships, notices and conversations. `POST /v1/system/users/{user_id}/anonymize` */
  anonymize_user: { input: { user_id: string; body: AnonymizeRequest; headers?: Record<string, string> }; answer: unknown };
  /** Apply health action. `POST /v1/workspaces/{workspace_id}/health/actions` */
  apply_health_action: { input: { workspace_id: string; body: HealthActionRequest; headers?: Record<string, string> }; answer: HealthActionResult };
  /** Approve. `POST /v1/memory-cards/{card_id}/approval` */
  approvals_approve: { input: { card_id: string; body: ApproveRequest; headers?: Record<string, string> }; answer: MemoryApprovalStatus };
  /** Status. `GET /v1/memory-cards/{card_id}/approval` */
  approvals_status: { input: { card_id: string; headers?: Record<string, string> }; answer: MemoryApprovalStatus };
  /** Withdraws the approval of the newest revision. `DELETE /v1/memory-cards/{card_id}/approval` */
  approvals_withdraw: { input: { card_id: string; headers?: Record<string, string> }; answer: MemoryApprovalStatus };
  /** Approve glossary term. `POST /v1/workspaces/{workspace_id}/glossary/{term_id}/approve` */
  approve_glossary_term: { input: { workspace_id: string; term_id: string; headers?: Record<string, string> }; answer: GlossaryTerm };
  /** Archive project. `POST /v1/projects/{project_id}/archive` */
  archive_project: { input: { project_id: string; headers?: Record<string, string> }; answer: Project };
  /** Artifact document preview. `GET /v1/artifacts/{artifact_id}/document-preview` */
  artifact_document_preview: { input: { artifact_id: string; headers?: Record<string, string> }; answer: DocumentPreview };
  /** Artifact table rows. `GET /v1/artifacts/{artifact_id}/table-rows` */
  artifact_table_rows: { input: { artifact_id: string; sheet?: number; offset?: number; sort?: number | null; descending?: boolean; filter?: string; headers?: Record<string, string> }; answer: TableRowsView };
  /** Ask workspace. `POST /v1/workspaces/{workspace_id}/ask` */
  ask_workspace: { input: { workspace_id: string; body: AskWorkspaceRequest; headers?: Record<string, string> }; answer: AskAnswer };
  /** Audit events. `GET /v1/system/audit` */
  audit_events: { input: { limit?: number | null; headers?: Record<string, string> }; answer: Array<SystemAuditEvent> };
  /** Create. `POST /v1/system/backups` */
  backup_create: { input: { headers?: Record<string, string> }; answer: BackupsResponse };
  /** Delete. `DELETE /v1/system/backups/{name}` */
  backup_delete: { input: { name: string; headers?: Record<string, string> }; answer: void };
  /** List. `GET /v1/system/backups` */
  backup_list: { input: { headers?: Record<string, string> }; answer: BackupsResponse };
  /** Seals a backup that the previous key made again with the current key. `POST /v1/system/backups/{name}/reseal` */
  backup_reseal: { input: { name: string; headers?: Record<string, string> }; answer: BackupsResponse };
  /** Restore. `POST /v1/system/backups/{name}/restore` */
  backup_restore: { input: { name: string; body: RestoreRequest; headers?: Record<string, string> }; answer: BackupsResponse };
  /** Begin upload. `POST /v1/workspaces/{workspace_id}/uploads` */
  begin_upload: { input: { workspace_id: string; body: BeginUploadRequest; idempotency_key?: string; headers?: Record<string, string> }; answer: UploadProgress };
  /** Brings a snoozed item back to the caller's list now. `DELETE /v1/workspaces/{workspace_id}/review/snoozes` */
  bring_back_review_item: { input: { workspace_id: string; kind: string; id: string; headers?: Record<string, string> }; answer: void };
  /** Moves, deletes or changes the evidence state of many files at once. `POST /v1/workspaces/{workspace_id}/artifacts/bulk` */
  bulk_artifacts: { input: { workspace_id: string; body: BulkArtifactsRequest; headers?: Record<string, string> }; answer: BulkArtifactsResponse };
  /** Reads up to 200 files, memory cards and tasks of a workspace by their ids. `POST /v1/workspaces/{workspace_id}/bulk-read` */
  bulk_read: { input: { workspace_id: string; body: BulkReadRequest; headers?: Record<string, string> }; answer: BulkReadResponse };
  /** Bulk update tasks. `POST /v1/workspaces/{workspace_id}/tasks/bulk` */
  bulk_update_tasks: { input: { workspace_id: string; body: BulkTasksRequest; headers?: Record<string, string> }; answer: BulkResult };
  /** Cancel job. `POST /v1/jobs/{job_id}/cancel` */
  cancel_job: { input: { job_id: string; headers?: Record<string, string> }; answer: IndexingJobStatus };
  /** Cancel upload. `DELETE /v1/workspaces/{workspace_id}/uploads/{upload_id}` */
  cancel_upload: { input: { workspace_id: string; upload_id: string; headers?: Record<string, string> }; answer: void };
  /** What changed behind a card's "needs review" flag (V0.6.9): for each reason, the earlier and current text of the cited file when an earlier version is kept, otherwise a plain statement of why it cannot be shown. `GET /v1/memory-cards/{card_id}/changes` */
  card_changes: { input: { card_id: string; headers?: Record<string, string> }; answer: MemoryChanges };
  /** Renames a file, moves it to a folder, or both. `PATCH /v1/artifacts/{artifact_id}` */
  change_artifact: { input: { artifact_id: string; body: { title?: string; folder_id?: string | null }; headers?: Record<string, string> }; answer: ArtifactSummary };
  /** Changes the fields sent of a memory card and keeps the others, its evidence too unless `citations` is sent. `PATCH /v1/memory-cards/{card_id}` */
  change_memory_card: { input: { card_id: string; body: { title?: string; body_markdown?: string; source?: string; confidence?: number | null; citations?: Array<Citation_sent> | null; expected_revision?: number | null }; headers?: Record<string, string> }; answer: MemoryCard };
  /** Changes the fields sent of a project and keeps the others. `PATCH /v1/projects/{project_id}` */
  change_project: { input: { project_id: string; body: { name?: string; goal?: string; status?: string | null; owner_user_id?: string | null; target_date?: string | null }; headers?: Record<string, string> }; answer: Project };
  /** Changes the fields sent of a task and keeps the others. `PATCH /v1/tasks/{task_id}` */
  change_task: { input: { task_id: string; body: { title?: string; description?: string; status?: string; state_id?: string | null; priority?: string; assignee_user_id?: string | null; artifact_id?: string | null; project_id?: string | null; milestone_id?: string | null; parent_task_id?: string | null; expected_version?: number | null; references?: Array<TaskReferenceInput>; due_at?: string | null }; headers?: Record<string, string> }; answer: CollaborationTask };
  /** Check connector. `POST /v1/workspaces/{workspace_id}/connectors/check` */
  check_connector: { input: { workspace_id: string; body: ConnectorLinkRequest; headers?: Record<string, string> }; answer: ConnectorAccessCheck };
  /** Tells an administrator whether the server can read a repository link, and what connecting it would index, without storing anything. `POST /v1/workspaces/{workspace_id}/repositories/check` */
  check_repository: { input: { workspace_id: string; body: RepositoryLinkRequest; headers?: Record<string, string> }; answer: RepoAccessCheck };
  /** The text a revision's citation pointed at (V0.6.10): the file as cited when it is unchanged or an earlier version with the recorded content is kept, otherwise the exact reason it cannot be shown. `GET /v1/memory-cards/{card_id}/revisions/{revision}/source` */
  cited_source: { input: { card_id: string; revision: string; index: number; headers?: Record<string, string> }; answer: CitedSource };
  /** Removes everything stored in a workspace and keeps the workspace, its members and its settings. `POST /v1/workspaces/{workspace_id}/cleanup` */
  clean_up_workspace: { input: { workspace_id: string; body: CleanUpWorkspaceRequest; headers?: Record<string, string> }; answer: void };
  /** Clear repository token. `DELETE /v1/repositories/{source_id}/token` */
  clear_repository_token: { input: { source_id: string; headers?: Record<string, string> }; answer: void };
  /** Clear search history. `DELETE /v1/workspaces/{workspace_id}/search/history` */
  clear_search_history: { input: { workspace_id: string; headers?: Record<string, string> }; answer: void };
  /** Two versions of a file compared line by line. `GET /v1/artifacts/{artifact_id}/compare` */
  compare_artifact_versions: { input: { artifact_id: string; from: number; to: number; headers?: Record<string, string> }; answer: VersionComparison };
  /** Compare revisions. `GET /v1/memory-cards/{card_id}/revisions/compare` */
  compare_revisions: { input: { card_id: string; from: number; to: number; headers?: Record<string, string> }; answer: MemoryRevisionComparison };
  /** Complete milestone. `POST /v1/milestones/{milestone_id}/complete` */
  complete_milestone: { input: { milestone_id: string; headers?: Record<string, string> }; answer: Milestone };
  /** Connect connector. `POST /v1/workspaces/{workspace_id}/connectors` */
  connect_connector: { input: { workspace_id: string; body: ConnectorLinkRequest; headers?: Record<string, string> }; answer: ConnectorSyncResponse };
  /** Connect repository. `POST /v1/workspaces/{workspace_id}/repositories` */
  connect_repository: { input: { workspace_id: string; body: RepositoryLinkRequest; headers?: Record<string, string> }; answer: RepositorySyncResponse };
  /** Copies the backups that have no checked second copy yet, now. `POST /v1/system/backups/copy` */
  copy_now: { input: { headers?: Record<string, string> }; answer: BackupsResponse };
  /** Create artifact comment. `POST /v1/artifacts/{artifact_id}/comments` */
  create_artifact_comment: { input: { artifact_id: string; body: SaveArtifactCommentRequest; idempotency_key?: string; headers?: Record<string, string> }; answer: ArtifactComment };
  /** Create collaboration task. `POST /v1/workspaces/{workspace_id}/tasks` */
  create_collaboration_task: { input: { workspace_id: string; body: SaveCollaborationTaskRequest; idempotency_key?: string; headers?: Record<string, string> }; answer: CollaborationTask };
  /** Makes or replaces a connector's webhook secret (workspace administrators). `POST /v1/connectors/{source_id}/webhook` */
  create_connector_webhook: { input: { source_id: string; headers?: Record<string, string> }; answer: WebhookCreated };
  /** Create destination. `POST /v1/workspaces/{workspace_id}/chat-destinations` */
  create_destination: { input: { workspace_id: string; body: DestinationRequest; headers?: Record<string, string> }; answer: ChatDestination };
  /** Create endpoint. `POST /v1/workspaces/{workspace_id}/outbound-endpoints` */
  create_endpoint: { input: { workspace_id: string; body: EndpointRequest; headers?: Record<string, string> }; answer: EndpointCreated };
  /** Create folder. `POST /v1/workspaces/{workspace_id}/folders` */
  create_folder: { input: { workspace_id: string; body: CreateFolderRequest; idempotency_key?: string; headers?: Record<string, string> }; answer: Folder };
  /** Makes a local task that follows a mirrored item up. `POST /v1/artifacts/{artifact_id}/follow-up` */
  create_follow_up: { input: { artifact_id: string; body?: FollowUpRequest; idempotency_key?: string; headers?: Record<string, string> }; answer: CollaborationTask };
  /** A person who can edit adds a term; it is approved at once. `POST /v1/workspaces/{workspace_id}/glossary` */
  create_glossary_term: { input: { workspace_id: string; body: GlossaryTermRequest; idempotency_key?: string; headers?: Record<string, string> }; answer: GlossaryTerm };
  /** Create memory card. `POST /v1/workspaces/{workspace_id}/memory-cards` */
  create_memory_card: { input: { workspace_id: string; body: CreateMemoryCardBody; idempotency_key?: string; headers?: Record<string, string> }; answer: MemoryCard };
  /** Create milestone. `POST /v1/projects/{project_id}/milestones` */
  create_milestone: { input: { project_id: string; body: SaveMilestoneRequest; idempotency_key?: string; headers?: Record<string, string> }; answer: Milestone };
  /** Create organization. `POST /v1/organizations` */
  create_organization: { input: { body: AbilityRequest; idempotency_key?: string; headers?: Record<string, string> }; answer: CairnAbility };
  /** Create organization invitation. `POST /v1/organizations/{organization_id}/invitations` */
  create_organization_invitation: { input: { organization_id: string; body: CreateInvitationRequest; headers?: Record<string, string> }; answer: CreatedInvitation };
  /** Create project. `POST /v1/workspaces/{workspace_id}/projects` */
  create_project: { input: { workspace_id: string; body: SaveProjectRequest; idempotency_key?: string; headers?: Record<string, string> }; answer: Project };
  /** Create recurring task. `POST /v1/workspaces/{workspace_id}/recurring-tasks` */
  create_recurring_task: { input: { workspace_id: string; body: SaveRecurringTaskRequest; idempotency_key?: string; headers?: Record<string, string> }; answer: RecurringTask };
  /** Makes or replaces a repository's webhook secret (workspace administrators). `POST /v1/repositories/{source_id}/webhook` */
  create_repository_webhook: { input: { source_id: string; headers?: Record<string, string> }; answer: WebhookCreated };
  /** Create saved search. `POST /v1/workspaces/{workspace_id}/saved-searches` */
  create_saved_search: { input: { workspace_id: string; body: SaveSearchRequest; idempotency_key?: string; headers?: Record<string, string> }; answer: SavedSearch };
  /** Makes an account for a program, with its first token: no password, no browser session. `POST /v1/system/service-accounts` */
  create_service_account: { input: { body: CreateServiceAccountRequest; headers?: Record<string, string> }; answer: CreatedServiceAccount };
  /** Makes another token for a program's account, to replace one that ends. `POST /v1/system/service-accounts/{user_id}/tokens` */
  create_service_token: { input: { user_id: string; body: ServiceTokenRequest; headers?: Record<string, string> }; answer: CreatedServiceAccount };
  /** Create task checklist item. `POST /v1/tasks/{task_id}/checklist` */
  create_task_checklist_item: { input: { task_id: string; body: CreateChecklistItemRequest; idempotency_key?: string; headers?: Record<string, string> }; answer: TaskChecklistItem };
  /** Create task label. `POST /v1/workspaces/{workspace_id}/task-labels` */
  create_task_label: { input: { workspace_id: string; body: SaveTaskLabelRequest; idempotency_key?: string; headers?: Record<string, string> }; answer: TaskLabel };
  /** Saves a view. `POST /v1/workspaces/{workspace_id}/task-views` */
  create_task_view: { input: { workspace_id: string; body: SaveTaskViewRequest; idempotency_key?: string; headers?: Record<string, string> }; answer: TaskView };
  /** Create text artifact. `POST /v1/workspaces/{workspace_id}/artifacts/text` */
  create_text_artifact: { input: { workspace_id: string; body: CreateTextArtifactRequest; idempotency_key?: string; headers?: Record<string, string> }; answer: SharedArtifactSummary };
  /** Create token. `POST /v1/profile/tokens` */
  create_token: { input: { body: CreateTokenRequest; headers?: Record<string, string> }; answer: CreatedToken };
  /** Create workflow state. `POST /v1/workspaces/{workspace_id}/workflow/states` */
  create_workflow_state: { input: { workspace_id: string; body: SaveWorkflowStateRequest; idempotency_key?: string; headers?: Record<string, string> }; answer: WorkflowState };
  /** Create workspace. `POST /v1/workspaces` */
  create_workspace: { input: { body: AbilityRequest; idempotency_key?: string; headers?: Record<string, string> }; answer: CairnAbility };
  /** Create workspace invitation. `POST /v1/workspaces/{workspace_id}/invitations` */
  create_workspace_invitation: { input: { workspace_id: string; body: CreateInvitationRequest; headers?: Record<string, string> }; answer: CreatedInvitation };
  /** Deactivates an account: it cannot sign in or use a token, its sessions, tokens and the invitations it sent end, and what it wrote stays. `POST /v1/system/users/{user_id}/deactivate` */
  deactivate_user: { input: { user_id: string; headers?: Record<string, string> }; answer: unknown };
  /** Delete artifact. `DELETE /v1/artifacts/{artifact_id}` */
  delete_artifact: { input: { artifact_id: string; headers?: Record<string, string> }; answer: void };
  /** Delete artifact comment. `DELETE /v1/comments/{comment_id}` */
  delete_artifact_comment: { input: { comment_id: string; headers?: Record<string, string> }; answer: void };
  /** Delete collaboration task. `DELETE /v1/tasks/{task_id}` */
  delete_collaboration_task: { input: { task_id: string; headers?: Record<string, string> }; answer: void };
  /** Delete connector. `DELETE /v1/connectors/{source_id}` */
  delete_connector: { input: { source_id: string; headers?: Record<string, string> }; answer: void };
  /** Delete connector webhook. `DELETE /v1/connectors/{source_id}/webhook` */
  delete_connector_webhook: { input: { source_id: string; headers?: Record<string, string> }; answer: void };
  /** Delete destination. `DELETE /v1/chat-destinations/{id}` */
  delete_destination: { input: { id: string; headers?: Record<string, string> }; answer: void };
  /** Delete endpoint. `DELETE /v1/outbound-endpoints/{endpoint_id}` */
  delete_endpoint: { input: { endpoint_id: string; headers?: Record<string, string> }; answer: void };
  /** Delete memory card. `DELETE /v1/memory-cards/{card_id}` */
  delete_memory_card: { input: { card_id: string; headers?: Record<string, string> }; answer: void };
  /** Delete milestone. `DELETE /v1/milestones/{milestone_id}` */
  delete_milestone: { input: { milestone_id: string; headers?: Record<string, string> }; answer: void };
  /** Delete repository. `DELETE /v1/repositories/{source_id}` */
  delete_repository: { input: { source_id: string; headers?: Record<string, string> }; answer: void };
  /** Delete repository webhook. `DELETE /v1/repositories/{source_id}/webhook` */
  delete_repository_webhook: { input: { source_id: string; headers?: Record<string, string> }; answer: void };
  /** Delete saved search. `DELETE /v1/saved-searches/{search_id}` */
  delete_saved_search: { input: { search_id: string; headers?: Record<string, string> }; answer: void };
  /** Delete search check. `DELETE /v1/workspaces/{workspace_id}/search-checks/{check_id}` */
  delete_search_check: { input: { workspace_id: string; check_id: string; headers?: Record<string, string> }; answer: void };
  /** Delete search pin. `DELETE /v1/workspaces/{workspace_id}/search-pins/{pin_id}` */
  delete_search_pin: { input: { workspace_id: string; pin_id: string; headers?: Record<string, string> }; answer: void };
  /** Delete task checklist item. `DELETE /v1/task-checklist/{item_id}` */
  delete_task_checklist_item: { input: { item_id: string; headers?: Record<string, string> }; answer: void };
  /** Delete task comment. `DELETE /v1/task-comments/{comment_id}` */
  delete_task_comment: { input: { comment_id: string; headers?: Record<string, string> }; answer: void };
  /** Delete task label. `DELETE /v1/task-labels/{label_id}` */
  delete_task_label: { input: { label_id: string; headers?: Record<string, string> }; answer: void };
  /** Delete task view. `DELETE /v1/task-views/{view_id}` */
  delete_task_view: { input: { view_id: string; headers?: Record<string, string> }; answer: void };
  /** Delete workflow state. `DELETE /v1/workflow-states/{state_id}` */
  delete_workflow_state: { input: { state_id: string; move_to?: string | null; headers?: Record<string, string> }; answer: void };
  /** Delete workspace. `DELETE /v1/workspaces/{workspace_id}` */
  delete_workspace: { input: { workspace_id: string; headers?: Record<string, string> }; answer: void };
  /** Download artifact file. `GET /v1/artifacts/{artifact_id}/file` */
  download_artifact_file: { input: { artifact_id: string; headers?: Record<string, string> }; answer: Response };
  /** A day's log file as a download. `GET /v1/system/logs/files/{day}` */
  download_log_file: { input: { day: string; headers?: Record<string, string> }; answer: Response };
  /** Who can open the workspace and why: each membership with its origin, and the system administrators who can open it without one. `GET /v1/workspaces/{workspace_id}/effective-access` */
  effective_access: { input: { workspace_id: string; headers?: Record<string, string> }; answer: unknown };
  /** Signs a user out of every device. `POST /v1/system/users/{user_id}/sessions/end` */
  end_user_sessions: { input: { user_id: string; headers?: Record<string, string> }; answer: void };
  /** `GET /v1/system/audit/export?format=&from=&to=`: the audit trail of a date range as a download. `GET /v1/system/audit/export` */
  export_audit: { input: { format?: string | null; from?: string | null; to?: string | null; scope?: string | null; headers?: Record<string, string> }; answer: Response };
  /** Export memory card. `GET /v1/memory-cards/{card_id}/export` */
  export_memory_card: { input: { card_id: string; headers?: Record<string, string> }; answer: Response };
  /** Browser session only (a token cannot take the whole account out); the person's own records, by their user id. `GET /v1/me/export` */
  export_my_data: { input: { headers?: Record<string, string> }; answer: Response };
  /** Export tasks csv. `GET /v1/workspaces/{workspace_id}/tasks/export.csv` */
  export_tasks_csv: { input: { workspace_id: string; view?: string | null; project_id?: string | null; milestone_id?: string | null; assignee?: string | null; priority?: string | null; status?: string | null; label?: string | null; state?: string | null; due_before?: string | null; due_after?: string | null; overdue?: boolean | null; q?: string | null; sort?: string | null; limit?: number | null; offset?: number | null; column_limit?: number | null; headers?: Record<string, string> }; answer: Response };
  /** `GET /v1/workspaces/{id}/export`: the workspace as an archive, for its owners and administrators. `GET /v1/workspaces/{workspace_id}/export` */
  export_workspace: { input: { workspace_id: string; headers?: Record<string, string> }; answer: Response };
  /** The workspace's setup as a template file to download (V0.2.191), for an owner or administrator. `GET /v1/workspaces/{workspace_id}/template/file` */
  export_workspace_template: { input: { workspace_id: string; id: string; name: string; headers?: Record<string, string> }; answer: Response };
  /** Finish upload. `POST /v1/workspaces/{workspace_id}/uploads/{upload_id}/finish` */
  finish_upload: { input: { workspace_id: string; upload_id: string; body: FinishUploadRequest; idempotency_key?: string; headers?: Record<string, string> }; answer: SharedArtifactSummary };
  /** Who joins this workspace without being asked, for anyone who can open it. `GET /v1/workspaces/{workspace_id}/access-policy` */
  get_access_policy: { input: { workspace_id: string; headers?: Record<string, string> }; answer: unknown };
  /** Get artifact. `GET /v1/artifacts/{artifact_id}` */
  get_artifact: { input: { artifact_id: string; headers?: Record<string, string> }; answer: ArtifactDetail };
  /** A repository file as it was at a commit (the one a citation names). `GET /v1/artifacts/{artifact_id}/at/{commit}` */
  get_artifact_at_commit: { input: { artifact_id: string; commit: string; headers?: Record<string, string> }; answer: RepoFileAtCommit };
  /** The owners `CODEOWNERS` names for a file, each with the workspace member it stands for (V0.3.15). `GET /v1/artifacts/{artifact_id}/code-owners` */
  get_artifact_code_owners: { input: { artifact_id: string; headers?: Record<string, string> }; answer: Array<CodeOwnerMatch> };
  /** What a decision file says about itself, or nothing when the file holds no record (V0.11.297). `GET /v1/artifacts/{artifact_id}/decision` */
  get_artifact_decision: { input: { artifact_id: string; headers?: Record<string, string> }; answer: DecisionRecord | null };
  /** What kind of document a file is, and why. `GET /v1/artifacts/{artifact_id}/kind` */
  get_artifact_kind: { input: { artifact_id: string; headers?: Record<string, string> }; answer: ArtifactKind };
  /** The labels on a file. `GET /v1/artifacts/{artifact_id}/labels` */
  get_artifact_labels: { input: { artifact_id: string; headers?: Record<string, string> }; answer: Array<TaskLabelTag> };
  /** Get artifact lifecycle. `GET /v1/artifacts/{artifact_id}/lifecycle` */
  get_artifact_lifecycle: { input: { artifact_id: string; headers?: Record<string, string> }; answer: ArtifactLifecycle };
  /** The items that name an artifact (issues, pull requests), and what the artifact itself names. `GET /v1/artifacts/{artifact_id}/mentions` */
  get_artifact_mentions: { input: { artifact_id: string; headers?: Record<string, string> }; answer: ArtifactMentions };
  /** The text of one version, current or earlier. `GET /v1/artifacts/{artifact_id}/versions/{version}` */
  get_artifact_version_text: { input: { artifact_id: string; version: string; headers?: Record<string, string> }; answer: ArtifactVersionText };
  /** Get assignment. `GET /v1/workspaces/{workspace_id}/review-assignment` */
  get_assignment: { input: { workspace_id: string; kind: string; id: string; headers?: Record<string, string> }; answer: ReviewAssignmentView };
  /** Get collaboration task. `GET /v1/tasks/{task_id}` */
  get_collaboration_task: { input: { task_id: string; headers?: Record<string, string> }; answer: CollaborationTask };
  /** Get connector. `GET /v1/connectors/{source_id}` */
  get_connector: { input: { source_id: string; headers?: Record<string, string> }; answer: ConnectorSource };
  /** Get digest settings. `GET /v1/workspaces/{workspace_id}/digests` */
  get_digest_settings: { input: { workspace_id: string; headers?: Record<string, string> }; answer: DigestSettings };
  /** Get embedding progress. `GET /v1/workspaces/{workspace_id}/embedding` */
  get_embedding_progress: { input: { workspace_id: string; headers?: Record<string, string> }; answer: EmbeddingProgress };
  /** Get file digest. `GET /v1/artifacts/{artifact_id}/digest` */
  get_file_digest: { input: { artifact_id: string; headers?: Record<string, string> }; answer: FileDigest | null };
  /** Get folder digest. `GET /v1/workspaces/{workspace_id}/folders/{folder_id}/digest` */
  get_folder_digest: { input: { workspace_id: string; folder_id: string; headers?: Record<string, string> }; answer: FileDigest | null };
  /** Get index exclusions. `GET /v1/workspaces/{workspace_id}/index-exclusions` */
  get_index_exclusions: { input: { workspace_id: string; headers?: Record<string, string> }; answer: IndexExclusionsView };
  /** Get job. `GET /v1/jobs/{job_id}` */
  get_job: { input: { job_id: string; headers?: Record<string, string> }; answer: IndexingJobStatus };
  /** The mail page: settings (never the password), what the outbox holds and the latest messages. `GET /v1/system/mail` */
  get_mail: { input: { limit?: number | null; headers?: Record<string, string> }; answer: MailOverview };
  /** Get maintenance. `GET /v1/system/maintenance` */
  get_maintenance: { input: { headers?: Record<string, string> }; answer: MaintenanceStatus };
  /** Get memory card. `GET /v1/memory-cards/{card_id}` */
  get_memory_card: { input: { card_id: string; headers?: Record<string, string> }; answer: MemoryCardDetail };
  /** Get milestone. `GET /v1/milestones/{milestone_id}` */
  get_milestone: { input: { milestone_id: string; headers?: Record<string, string> }; answer: Milestone };
  /** What a person chose for each kind of notice (the default is both). `GET /v1/profile/notification-preferences` */
  get_notification_preferences: { input: { headers?: Record<string, string> }; answer: Array<NotificationPreference> };
  /** Get onboarding. `GET /v1/workspaces/{workspace_id}/onboarding` */
  get_onboarding: { input: { workspace_id: string; headers?: Record<string, string> }; answer: WorkspaceOnboarding };
  /** Get policy. `GET /v1/workspaces/{workspace_id}/approval-policy` */
  get_policy: { input: { workspace_id: string; headers?: Record<string, string> }; answer: Policy };
  /** Get profile. `GET /v1/profile` */
  get_profile: { input: { headers?: Record<string, string> }; answer: UserProfileResponse };
  /** Get project. `GET /v1/projects/{project_id}` */
  get_project: { input: { project_id: string; headers?: Record<string, string> }; answer: Project };
  /** The project with what its brief cites. `GET /v1/projects/{project_id}/brief` */
  get_project_brief: { input: { project_id: string; headers?: Record<string, string> }; answer: ProjectBrief };
  /** Get project update. `GET /v1/project-updates/{update_id}` */
  get_project_update: { input: { update_id: string; headers?: Record<string, string> }; answer: ProjectUpdate };
  /** What the product can offer someone about to write an update: the counts as they are, the milestones and the tasks that are blocked, and the update before. **It never suggests a health**: that is the author's judgement. `GET /v1/projects/{project_id}/update-draft` */
  get_project_update_draft: { input: { project_id: string; headers?: Record<string, string> }; answer: ProjectUpdateDraft };
  /** Get recurring task. `GET /v1/recurring-tasks/{recurring_id}` */
  get_recurring_task: { input: { recurring_id: string; headers?: Record<string, string> }; answer: RecurringDetail };
  /** Get repository. `GET /v1/repositories/{source_id}` */
  get_repository: { input: { source_id: string; headers?: Record<string, string> }; answer: RepoSource };
  /** The repository page: its sync state, the overview of what it holds, and the last AI summary. `GET /v1/repositories/{source_id}/detail` */
  get_repository_detail: { input: { source_id: string; headers?: Record<string, string> }; answer: RepositoryDetailResponse };
  /** Get retrieval facets. `GET /v1/workspaces/{workspace_id}/retrieval-facets` */
  get_retrieval_facets: { input: { workspace_id: string; headers?: Record<string, string> }; answer: RetrievalFacetsResponse };
  /** Get search language. `GET /v1/workspaces/{workspace_id}/search-language` */
  get_search_language: { input: { workspace_id: string; headers?: Record<string, string> }; answer: SearchLanguageView };
  /** The board: the same filtered work as the list, one column for each workflow state, each with its count and its first tasks. `GET /v1/workspaces/{workspace_id}/task-board` */
  get_task_board: { input: { workspace_id: string; view?: string | null; project_id?: string | null; milestone_id?: string | null; assignee?: string | null; priority?: string | null; status?: string | null; label?: string | null; state?: string | null; due_before?: string | null; due_after?: string | null; overdue?: boolean | null; q?: string | null; sort?: string | null; limit?: number | null; offset?: number | null; column_limit?: number | null; headers?: Record<string, string> }; answer: TaskBoard };
  /** A task by its identifier: `T-12`, `12` or its id. `GET /v1/workspaces/{workspace_id}/tasks/{task_ref}` */
  get_task_detail: { input: { workspace_id: string; task_ref: string; headers?: Record<string, string> }; answer: TaskDetail };
  /** Get task watch. `GET /v1/tasks/{task_id}/watch` */
  get_task_watch: { input: { task_id: string; headers?: Record<string, string> }; answer: TaskWatch };
  /** Get text recognition. `GET /v1/workspaces/{workspace_id}/text-recognition` */
  get_text_recognition: { input: { workspace_id: string; headers?: Record<string, string> }; answer: TextRecognitionView };
  /** Get workflow. `GET /v1/workspaces/{workspace_id}/workflow` */
  get_workflow: { input: { workspace_id: string; headers?: Record<string, string> }; answer: Array<WorkflowState> };
  /** Health. `GET /health` */
  health: { input: { headers?: Record<string, string> }; answer: HealthResponse };
  /** `GET /v1/workspaces/import/jobs/{id}`: where a background import is. `GET /v1/workspaces/import/jobs/{job_id}` */
  import_job: { input: { job_id: string; headers?: Record<string, string> }; answer: ImportJobStatus };
  /** Import tasks csv. `POST /v1/workspaces/{workspace_id}/tasks/import` */
  import_tasks_csv: { input: { workspace_id: string; body: ImportTasksRequest; headers?: Record<string, string> }; answer: CsvImportReport };
  /** `POST /v1/workspaces/import?organization_id=&dry_run=&name=`: the body is the archive. 200 with a report for a dry run, 201 with the new workspace. `POST /v1/workspaces/import` */
  import_workspace: { input: { organization_id?: string; workspace_id?: string | null; dry_run?: boolean; name?: string | null; background?: boolean; body: Blob | Uint8Array<ArrayBuffer>; headers?: Record<string, string> }; answer: Response };
  /** Re-indexes one artifact. `POST /v1/artifacts/{artifact_id}/index` */
  index_artifact: { input: { artifact_id: string; headers?: Record<string, string> }; answer: IndexingJobStatus };
  /** Re-indexes the whole workspace. `POST /v1/workspaces/{workspace_id}/index` */
  index_workspace: { input: { workspace_id: string; headers?: Record<string, string> }; answer: IndexingJobStatus };
  /** System › Users: a one-time link that lets the user choose a new password. `POST /v1/system/users/{user_id}/password-reset` */
  issue_password_reset: { input: { user_id: string; headers?: Record<string, string> }; answer: IssuedPasswordReset };
  /** List archive. `GET /v1/artifacts/{artifact_id}/archive` */
  list_archive: { input: { artifact_id: string; headers?: Record<string, string> }; answer: ArchiveView };
  /** List artifact chunks. `GET /v1/artifacts/{artifact_id}/chunks` */
  list_artifact_chunks: { input: { artifact_id: string; limit?: number | null; cursor?: string | null; headers?: Record<string, string> }; answer: Array<Chunk> };
  /** List artifact comments. `GET /v1/artifacts/{artifact_id}/comments` */
  list_artifact_comments: { input: { artifact_id: string; limit?: number | null; cursor?: string | null; headers?: Record<string, string> }; answer: Array<ArtifactComment> };
  /** List artifact index failures. `GET /v1/workspaces/{workspace_id}/artifacts/index-failures` */
  list_artifact_index_failures: { input: { workspace_id: string; headers?: Record<string, string> }; answer: Array<ArtifactIndexFailure> };
  /** List artifact lifecycle events. `GET /v1/artifacts/{artifact_id}/lifecycle/history` */
  list_artifact_lifecycle_events: { input: { artifact_id: string; headers?: Record<string, string> }; answer: Array<ArtifactLifecycleEvent> };
  /** Every version of an uploaded file, the current one first. `GET /v1/artifacts/{artifact_id}/versions` */
  list_artifact_versions: { input: { artifact_id: string; headers?: Record<string, string> }; answer: Array<ArtifactVersion> };
  /** List artifacts. `GET /v1/workspaces/{workspace_id}/artifacts` */
  list_artifacts: { input: { workspace_id: string; limit?: number | null; offset?: number | null; cursor?: string | null; headers?: Record<string, string> }; answer: Array<SharedArtifactSummary> };
  /** The direct sub-tasks of a task, open ones first. `GET /v1/tasks/{task_id}/children` */
  list_child_tasks: { input: { task_id: string; headers?: Record<string, string> }; answer: Array<CollaborationTask> };
  /** List collaboration tasks. `GET /v1/workspaces/{workspace_id}/tasks` */
  list_collaboration_tasks: { input: { workspace_id: string; label?: string | null; limit?: number | null; cursor?: string | null; headers?: Record<string, string> }; answer: Array<CollaborationTask> };
  /** The calls a connector's webhook received (writers). `GET /v1/connectors/{source_id}/webhook/deliveries` */
  list_connector_webhook_deliveries: { input: { source_id: string; headers?: Record<string, string> }; answer: Array<WebhookDelivery> };
  /** List connectors. `GET /v1/workspaces/{workspace_id}/connectors` */
  list_connectors: { input: { workspace_id: string; headers?: Record<string, string> }; answer: ConnectorsResponse };
  /** List deliveries. `GET /v1/outbound-endpoints/{endpoint_id}/deliveries` */
  list_deliveries: { input: { endpoint_id: string; limit?: number | null; headers?: Record<string, string> }; answer: Array<OutboundDelivery> };
  /** List destinations. `GET /v1/workspaces/{workspace_id}/chat-destinations` */
  list_destinations: { input: { workspace_id: string; headers?: Record<string, string> }; answer: DestinationsResponse };
  /** List endpoints. `GET /v1/workspaces/{workspace_id}/outbound-endpoints` */
  list_endpoints: { input: { workspace_id: string; headers?: Record<string, string> }; answer: EndpointsResponse };
  /** List folders. `GET /v1/workspaces/{workspace_id}/folders` */
  list_folders: { input: { workspace_id: string; limit?: number | null; cursor?: string | null; headers?: Record<string, string> }; answer: Array<Folder> };
  /** The tracker's state of a mirrored item, and every local task and project that cites it. `GET /v1/artifacts/{artifact_id}/follow-ups` */
  list_follow_ups: { input: { artifact_id: string; headers?: Record<string, string> }; answer: ItemFollowUps };
  /** The glossary of a workspace, proposed terms included (V0.11.301). `GET /v1/workspaces/{workspace_id}/glossary` */
  list_glossary: { input: { workspace_id: string; limit?: number | null; cursor?: string | null; headers?: Record<string, string> }; answer: Array<GlossaryTerm> };
  /** The guests of the workspace and when their access ends, for its administrators. `GET /v1/workspaces/{workspace_id}/guests` */
  list_guests: { input: { workspace_id: string; headers?: Record<string, string> }; answer: unknown };
  /** List memory cards. `GET /v1/workspaces/{workspace_id}/memory-cards` */
  list_memory_cards: { input: { workspace_id: string; limit?: number | null; cursor?: string | null; headers?: Record<string, string> }; answer: Array<MemoryCardSummary> };
  /** List milestones. `GET /v1/projects/{project_id}/milestones` */
  list_milestones: { input: { project_id: string; headers?: Record<string, string> }; answer: Array<Milestone> };
  /** List names in files. `GET /v1/workspaces/{workspace_id}/names` */
  list_names_in_files: { input: { workspace_id: string; headers?: Record<string, string> }; answer: Array<NameInFiles> };
  /** List notifications. `GET /v1/notifications` */
  list_notifications: { input: { headers?: Record<string, string> }; answer: Array<SharedNotification> };
  /** List organization invitations. `GET /v1/organizations/{organization_id}/invitations` */
  list_organization_invitations: { input: { organization_id: string; headers?: Record<string, string> }; answer: Array<Invitation> };
  /** List organization members. `GET /v1/organizations/{organization_id}/members` */
  list_organization_members: { input: { organization_id: string; limit?: number | null; cursor?: string | null; headers?: Record<string, string> }; answer: Array<OrganizationMember> };
  /** The organization's templates, newest version of each. `GET /v1/organizations/{organization_id}/templates` */
  list_organization_templates: { input: { organization_id: string; headers?: Record<string, string> }; answer: Array<OrganizationTemplateView> };
  /** The caller's organizations; every organization for a system administrator. `GET /v1/organizations` */
  list_organizations: { input: { headers?: Record<string, string> }; answer: Array<Organization> };
  /** The latest messages of the outbox, newest first (administrators). `GET /v1/system/mail/outbox` */
  list_outbox: { input: { limit?: number | null; headers?: Record<string, string> }; answer: Array<MailOutboxEntry> };
  /** `GET /v1/profile/ai-keys`: the cloud providers a key can be given for, and whether the caller gave one. `GET /v1/profile/ai-keys` */
  list_own_ai_keys: { input: { headers?: Record<string, string> }; answer: OwnKeys };
  /** List profile tasks. `GET /v1/profile/tasks` */
  list_profile_tasks: { input: { headers?: Record<string, string> }; answer: Array<CollaborationTask> };
  /** List project updates. `GET /v1/projects/{project_id}/updates` */
  list_project_updates: { input: { project_id: string; include?: string | null; headers?: Record<string, string> }; answer: Array<ProjectUpdate> };
  /** List projects. `GET /v1/workspaces/{workspace_id}/projects` */
  list_projects: { input: { workspace_id: string; status?: string | null; limit?: number | null; cursor?: string | null; headers?: Record<string, string> }; answer: Array<Project> };
  /** The backlinks of a card or a file: the projects whose brief cites it. `GET /v1/workspaces/{workspace_id}/projects/citing` */
  list_projects_citing: { input: { workspace_id: string; kind: string; target_id: string; headers?: Record<string, string> }; answer: Array<Project> };
  /** List recurring tasks. `GET /v1/workspaces/{workspace_id}/recurring-tasks` */
  list_recurring_tasks: { input: { workspace_id: string; limit?: number | null; cursor?: string | null; headers?: Record<string, string> }; answer: Array<RecurringTask> };
  /** List related items. `GET /v1/artifacts/{artifact_id}/related` */
  list_related_items: { input: { artifact_id: string; headers?: Record<string, string> }; answer: Array<RelatedItem> };
  /** List repositories. `GET /v1/workspaces/{workspace_id}/repositories` */
  list_repositories: { input: { workspace_id: string; headers?: Record<string, string> }; answer: RepositoriesResponse };
  /** List repository files. `GET /v1/repositories/{source_id}/files` */
  list_repository_files: { input: { source_id: string; limit?: number | null; cursor?: string | null; headers?: Record<string, string> }; answer: Array<RepoFile> };
  /** The calls a repository's webhook received (writers). `GET /v1/repositories/{source_id}/webhook/deliveries` */
  list_repository_webhook_deliveries: { input: { source_id: string; headers?: Record<string, string> }; answer: Array<WebhookDelivery> };
  /** List revisions. `GET /v1/memory-cards/{card_id}/revisions` */
  list_revisions: { input: { card_id: string; limit?: number | null; before?: number | null; headers?: Record<string, string> }; answer: Array<MemoryRevision> };
  /** List saved searches. `GET /v1/workspaces/{workspace_id}/saved-searches` */
  list_saved_searches: { input: { workspace_id: string; headers?: Record<string, string> }; answer: Array<SavedSearch> };
  /** The saved searches of a workspace the caller is told about. `GET /v1/workspaces/{workspace_id}/search-alerts` */
  list_search_alerts: { input: { workspace_id: string; headers?: Record<string, string> }; answer: Array<string> };
  /** List search checks. `GET /v1/workspaces/{workspace_id}/search-checks` */
  list_search_checks: { input: { workspace_id: string; headers?: Record<string, string> }; answer: Array<SearchCheck> };
  /** The requests the caller may see: all of a workspace's for an owner or administrator, their own for anyone else. `GET /v1/workspaces/{workspace_id}/search-feedback` */
  list_search_feedback: { input: { workspace_id: string; status?: string | null; headers?: Record<string, string> }; answer: Array<SearchFeedback> };
  /** List search pins. `GET /v1/workspaces/{workspace_id}/search-pins` */
  list_search_pins: { input: { workspace_id: string; q?: string | null; headers?: Record<string, string> }; answer: Array<SearchPin> };
  /** List task checklist. `GET /v1/tasks/{task_id}/checklist` */
  list_task_checklist: { input: { task_id: string; headers?: Record<string, string> }; answer: Array<TaskChecklistItem> };
  /** List task comments. `GET /v1/tasks/{task_id}/comments` */
  list_task_comments: { input: { task_id: string; limit?: number | null; cursor?: string | null; headers?: Record<string, string> }; answer: Array<TaskComment> };
  /** List task dependencies. `GET /v1/tasks/{task_id}/dependencies` */
  list_task_dependencies: { input: { task_id: string; headers?: Record<string, string> }; answer: TaskDependencies };
  /** List task labels. `GET /v1/workspaces/{workspace_id}/task-labels` */
  list_task_labels: { input: { workspace_id: string; headers?: Record<string, string> }; answer: Array<TaskLabel> };
  /** List task page. `GET /v1/workspaces/{workspace_id}/task-list` */
  list_task_page: { input: { workspace_id: string; view?: string | null; project_id?: string | null; milestone_id?: string | null; assignee?: string | null; priority?: string | null; status?: string | null; label?: string | null; state?: string | null; due_before?: string | null; due_after?: string | null; overdue?: boolean | null; q?: string | null; sort?: string | null; limit?: number | null; offset?: number | null; column_limit?: number | null; headers?: Record<string, string> }; answer: TaskPage };
  /** List task references. `GET /v1/tasks/{task_id}/references` */
  list_task_references: { input: { task_id: string; headers?: Record<string, string> }; answer: Array<TaskReference> };
  /** List task views. `GET /v1/workspaces/{workspace_id}/task-views` */
  list_task_views: { input: { workspace_id: string; headers?: Record<string, string> }; answer: Array<TaskView> };
  /** The tasks of a workspace that cite a file or a memory card, newest first (V0.11.11): the other direction of a task's references, so a card or a file can show the work that cites it. `GET /v1/workspaces/{workspace_id}/tasks/citing` */
  list_tasks_citing: { input: { workspace_id: string; kind: string; target_id: string; headers?: Record<string, string> }; answer: Array<FollowUpTask> };
  /** The templates this server offers, `general` first: the built-in and operator templates, and the ones saved by an organization the person belongs to. `GET /v1/templates` */
  list_templates: { input: { headers?: Record<string, string> }; answer: Array<TemplateSummary> };
  /** List tokens. `GET /v1/profile/tokens` */
  list_tokens: { input: { headers?: Record<string, string> }; answer: Array<PersonalAccessToken> };
  /** What can be put back. `GET /v1/workspaces/{workspace_id}/trash` */
  list_trash: { input: { workspace_id: string; headers?: Record<string, string> }; answer: Array<TrashItem> };
  /** List users. `GET /v1/system/users` */
  list_users: { input: { limit?: number | null; cursor?: string | null; headers?: Record<string, string> }; answer: Array<SystemUser> };
  /** List workspace activity. `GET /v1/workspaces/{workspace_id}/activity` */
  list_workspace_activity: { input: { workspace_id: string; headers?: Record<string, string> }; answer: Array<WorkspaceActivityEvent> };
  /** List workspace invitations. `GET /v1/workspaces/{workspace_id}/invitations` */
  list_workspace_invitations: { input: { workspace_id: string; headers?: Record<string, string> }; answer: Array<Invitation> };
  /** List workspace jobs. `GET /v1/workspaces/{workspace_id}/jobs` */
  list_workspace_jobs: { input: { workspace_id: string; kind?: string | null; status?: string | null; limit?: number | null; cursor?: string | null; headers?: Record<string, string> }; answer: Array<IndexingJobStatus> };
  /** List workspace members. `GET /v1/workspaces/{workspace_id}/members` */
  list_workspace_members: { input: { workspace_id: string; limit?: number | null; cursor?: string | null; headers?: Record<string, string> }; answer: Array<WorkspaceMember> };
  /** The caller's workspaces; every workspace for a system administrator. `GET /v1/workspaces` */
  list_workspaces: { input: { headers?: Record<string, string> }; answer: Array<SharedWorkspace> };
  /** The day files kept, and how logging is set up now. `GET /v1/system/logs/files` */
  log_files: { input: { headers?: Record<string, string> }; answer: LogFilesResponse };
  /** Login. `POST /v1/auth/login` */
  login: { input: { body: LoginRequest; headers?: Record<string, string> }; answer: TokenResponse };
  /** Logout. `POST /v1/auth/logout` */
  logout: { input: { body: RefreshRequest; headers?: Record<string, string> }; answer: void };
  /** Logout everywhere. `POST /v1/auth/logout-all` */
  logout_everywhere: { input: { body?: LogoutEverywhereRequest; headers?: Record<string, string> }; answer: void };
  /** Mark all notifications read. `POST /v1/notifications/read-all` */
  mark_all_notifications_read: { input: { headers?: Record<string, string> }; answer: void };
  /** Mark notification read. `POST /v1/notifications/{notification_id}/read` */
  mark_notification_read: { input: { notification_id: string; headers?: Record<string, string> }; answer: SharedNotification };
  /** Mcp. `POST /v1/mcp` */
  mcp: { input: { body: unknown; headers?: Record<string, string> }; answer: Response };
  /** Moves every task of one label to another and removes the first. `POST /v1/task-labels/{label_id}/merge` */
  merge_task_labels: { input: { label_id: string; body: MergeTaskLabelRequest; headers?: Record<string, string> }; answer: TaskLabel };
  /** Move artifact. `PUT /v1/artifacts/{artifact_id}/folder` */
  move_artifact: { input: { artifact_id: string; body: MoveArtifactRequest; headers?: Record<string, string> }; answer: SharedArtifactSummary };
  /** Moves a folder, with its contents, below another folder or to the top level. `POST /v1/workspaces/{workspace_id}/folders/{folder_id}/move` */
  move_folder: { input: { workspace_id: string; folder_id: string; body: MoveFolderRequest; headers?: Record<string, string> }; answer: Folder };
  /** Moves a task to another column: the same save as any status change, with the same version check, so a move that loses a race or is not allowed answers with the reason and (for a stale one) the task as it is now, and the client can put the card back. `POST /v1/tasks/{task_id}/move` */
  move_task: { input: { task_id: string; body: MoveTaskRequest; headers?: Record<string, string> }; answer: CollaborationTask };
  /** My work. `GET /v1/profile/work` */
  my_work: { input: { headers?: Record<string, string> }; answer: MyWork };
  /** Offboards an account in one guarded step: everything it owns and every open task and review goes to the person chosen, then the account is deactivated and the result is checked. `POST /v1/system/users/{user_id}/offboard` */
  offboard_user: { input: { user_id: string; body: OffboardRequest; headers?: Record<string, string> }; answer: unknown };
  /** What offboarding an account involves, before anything is done: what it owns, its open tasks and reviews, and what deactivating ends. `GET /v1/system/users/{user_id}/offboarding` */
  offboarding_preview: { input: { user_id: string; headers?: Record<string, string> }; answer: unknown };
  /** Counts that a reader opened a pinned result. `POST /v1/workspaces/{workspace_id}/search-pins/{pin_id}/open` */
  open_search_pin: { input: { workspace_id: string; pin_id: string; headers?: Record<string, string> }; answer: void };
  /** The description of this API (V0.12.157), as `scripts/build-openapi.mjs` wrote it when the server was built. `GET /v1/openapi.json` */
  openapi: { input: { headers?: Record<string, string> }; answer: Response };
  /** The Overview tab of an organization: totals, one row for each workspace of it the caller can open, and its recent activity. `GET /v1/organizations/{organization_id}/overview` */
  organization_overview: { input: { organization_id: string; headers?: Record<string, string> }; answer: OrganizationOverviewResponse };
  /** Every saved version of one template, newest first, with its file. `GET /v1/organizations/{organization_id}/templates/{template_id}/versions` */
  organization_template_versions: { input: { organization_id: string; template_id: string; headers?: Record<string, string> }; answer: Array<OrganizationTemplateVersion> };
  /** Pause recurring task. `POST /v1/recurring-tasks/{recurring_id}/pause` */
  pause_recurring_task: { input: { recurring_id: string; headers?: Record<string, string> }; answer: RecurringTask };
  /** What a policy change would do, before it is made. `POST /v1/workspaces/{workspace_id}/access-policy/preview` */
  preview_access_policy: { input: { workspace_id: string; body: AccessPolicyRequest; headers?: Record<string, string> }; answer: unknown };
  /** Preview archive entry. `GET /v1/artifacts/{artifact_id}/archive-entry` */
  preview_archive_entry: { input: { artifact_id: string; name: string; headers?: Record<string, string> }; answer: DocumentPreview };
  /** What moving a folder would do, before it is done (V0.6.24): what is inside, what stays attached, where it would end up and, when the move would be refused, why. `GET /v1/workspaces/{workspace_id}/folders/{folder_id}/move-preview` */
  preview_folder_move: { input: { workspace_id: string; folder_id: string; parent_id?: string | null; headers?: Record<string, string> }; answer: FolderMovePreview };
  /** Public: what an invitation link is for, so the invitee knows what they join before creating an account or signing in. `POST /v1/invitations/preview` */
  preview_invitation: { input: { body: TokenBody; headers?: Record<string, string> }; answer: InvitationPreview };
  /** Shows the publisher exactly what readers get (V0.8.17): the snapshot while it is live, and nothing once it is withdrawn or stale. `GET /v1/publications/{id}/public-preview` */
  public_preview: { input: { id: string; headers?: Record<string, string> }; answer: PublicPreview };
  /** List. `GET /v1/workspaces/{workspace_id}/publications` */
  publications_list: { input: { workspace_id: string; limit?: number | null; cursor?: string | null; headers?: Record<string, string> }; answer: Array<PublicationView> };
  /** Preview. `POST /v1/artifacts/{artifact_id}/publication-preview` */
  publications_preview: { input: { artifact_id: string; headers?: Record<string, string> }; answer: SnapshotPreview };
  /** Publish. `POST /v1/artifacts/{artifact_id}/publication` */
  publications_publish: { input: { artifact_id: string; body: PublishRequest; headers?: Record<string, string> }; answer: Publication };
  /** Replaces the snapshot with the original as it is now, after the publisher reviewed the new preview, and makes it live again. `POST /v1/publications/{id}/republish` */
  publications_republish: { input: { id: string; body: PublishRequest; headers?: Record<string, string> }; answer: PublicationView };
  /** Withdraw. `POST /v1/publications/{id}/withdraw` */
  publications_withdraw: { input: { id: string; headers?: Record<string, string> }; answer: PublicationView };
  /** Publish project update. `POST /v1/projects/{project_id}/updates` */
  publish_project_update: { input: { project_id: string; body: SaveProjectUpdateRequest; idempotency_key?: string; headers?: Record<string, string> }; answer: ProjectUpdate };
  /** Removes an item from trash for good. `DELETE /v1/workspaces/{workspace_id}/trash/{trash_id}` */
  purge_trash_item: { input: { workspace_id: string; trash_id: string; headers?: Record<string, string> }; answer: void };
  /** Put branding. `PUT /v1/system/instance` */
  put_branding: { input: { body: Branding_sent; headers?: Record<string, string> }; answer: Branding };
  /** Saves the mail server. `PUT /v1/system/mail` */
  put_mail: { input: { body: MailSettingsRequest; headers?: Record<string, string> }; answer: MailOverview };
  /** Query artifacts. `POST /v1/workspaces/{workspace_id}/artifacts/query` */
  query_artifacts: { input: { workspace_id: string; limit?: number | null; offset?: number | null; cursor?: string | null; body: QueryArtifactsRequest; headers?: Record<string, string> }; answer: Array<SharedArtifactSummary> };
  /** Lets a deactivated account sign in again, with the password it had. `POST /v1/system/users/{user_id}/reactivate` */
  reactivate_user: { input: { user_id: string; headers?: Record<string, string> }; answer: void };
  /** What the index read in a file, for whoever may read the file: the preview of a result and the search inside a file. `GET /v1/artifacts/{artifact_id}/passages` */
  read_passages: { input: { artifact_id: string; around?: string | null; headers?: Record<string, string> }; answer: Array<ReadPassage> };
  /** How a search is read: its words, its signs, and what the workspace adds. `GET /v1/workspaces/{workspace_id}/search/reading` */
  read_search: { input: { workspace_id: string; q?: string; headers?: Record<string, string> }; answer: SearchReading };
  /** Readiness for load balancers and orchestrators: the database answers. `GET /health/ready` */
  readiness: { input: { headers?: Record<string, string> }; answer: ReadinessResponse };
  /** Public. `POST /v1/webhooks/connectors/{source_id}` */
  receive_connector_webhook: { input: { source_id: string; body: Blob | Uint8Array<ArrayBuffer>; headers?: Record<string, string> }; answer: unknown };
  /** Public. `POST /v1/webhooks/repositories/{source_id}` */
  receive_repository_webhook: { input: { source_id: string; body: Blob | Uint8Array<ArrayBuffer>; headers?: Record<string, string> }; answer: unknown };
  /** Exchanges a valid refresh token for a new access token and a rotated refresh token. `POST /v1/auth/refresh` */
  refresh_session: { input: { body: RefreshRequest; headers?: Record<string, string> }; answer: TokenResponse };
  /** Lets a quarantined connector's evidence be served again, after the source answers for the partition with the stored token (V0.8.2). `POST /v1/connectors/{source_id}/release` */
  release_connector: { input: { source_id: string; headers?: Record<string, string> }; answer: ConnectorSource };
  /** Remove organization member. `DELETE /v1/organizations/{organization_id}/members/{user_id}` */
  remove_organization_member: { input: { organization_id: string; user_id: string; headers?: Record<string, string> }; answer: void };
  /** `DELETE /v1/profile/ai-keys/{connection_id}`: works while keys are not allowed too, so that one can always be taken back. `DELETE /v1/profile/ai-keys/{connection_id}` */
  remove_own_ai_key: { input: { connection_id: string; headers?: Record<string, string> }; answer: void };
  /** Remove project reference. `DELETE /v1/projects/{project_id}/references/{reference_id}` */
  remove_project_reference: { input: { project_id: string; reference_id: string; headers?: Record<string, string> }; answer: void };
  /** Remove task dependency. `DELETE /v1/task-dependencies/{dependency_id}` */
  remove_task_dependency: { input: { dependency_id: string; headers?: Record<string, string> }; answer: void };
  /** Remove task reference. `DELETE /v1/tasks/{task_id}/references/{reference_id}` */
  remove_task_reference: { input: { task_id: string; reference_id: string; headers?: Record<string, string> }; answer: void };
  /** Takes a typed link away. `DELETE /v1/workspaces/{workspace_id}/typed-links` */
  remove_typed_link: { input: { workspace_id: string; from_kind: string; from_id: string; to_kind: string; to_id: string; relation: string; headers?: Record<string, string> }; answer: Array<Connection> };
  /** Remove workspace member. `DELETE /v1/workspaces/{workspace_id}/members/{user_id}` */
  remove_workspace_member: { input: { workspace_id: string; user_id: string; headers?: Record<string, string> }; answer: void };
  /** The layout-accurate PDF of an Office file, once its conversion is done. `GET /v1/artifacts/{artifact_id}/rendered-preview` */
  rendered_preview_pdf: { input: { artifact_id: string; headers?: Record<string, string> }; answer: Response };
  /** Rendered preview status. `GET /v1/artifacts/{artifact_id}/rendered-preview/status` */
  rendered_preview_status: { input: { artifact_id: string; headers?: Record<string, string> }; answer: RenderStatusResponse };
  /** Reopen milestone. `POST /v1/milestones/{milestone_id}/reopen` */
  reopen_milestone: { input: { milestone_id: string; headers?: Record<string, string> }; answer: Milestone };
  /** Asks a matched owner to review a file (V0.3.15). `POST /v1/artifacts/{artifact_id}/review-requests` */
  request_artifact_review: { input: { artifact_id: string; body: ReviewRequestBody; idempotency_key?: string; headers?: Record<string, string> }; answer: CollaborationTask };
  /** Sends a delivery to a connector again (writers). `POST /v1/connectors/{source_id}/webhook/deliveries/{delivery_id}/resend` */
  resend_connector_webhook_delivery: { input: { source_id: string; delivery_id: string; headers?: Record<string, string> }; answer: ResendAnswer_webhooks };
  /** Sends a delivery to a repository again (writers). `POST /v1/repositories/{source_id}/webhook/deliveries/{delivery_id}/resend` */
  resend_repository_webhook_delivery: { input: { source_id: string; delivery_id: string; headers?: Record<string, string> }; answer: ResendAnswer_webhooks };
  /** Restores a setting's server default. `DELETE /v1/system/settings/{key}` */
  reset_setting: { input: { key: string; headers?: Record<string, string> }; answer: SettingsResponse };
  /** Resolve search feedback. `POST /v1/workspaces/{workspace_id}/search-feedback/{feedback_id}/resolve` */
  resolve_search_feedback: { input: { workspace_id: string; feedback_id: string; body: ResolveFeedback; headers?: Record<string, string> }; answer: SearchFeedback };
  /** Makes an earlier version of a file its current content again, as a new version (V0.3.8). `POST /v1/artifacts/{artifact_id}/versions/{version}/restore` */
  restore_artifact_version: { input: { artifact_id: string; version: string; headers?: Record<string, string> }; answer: SharedArtifactSummary };
  /** Restore project. `POST /v1/projects/{project_id}/restore` */
  restore_project: { input: { project_id: string; headers?: Record<string, string> }; answer: Project };
  /** Restore revision. `POST /v1/memory-cards/{card_id}/revisions/{revision}/restore` */
  restore_revision: { input: { card_id: string; revision: string; headers?: Record<string, string> }; answer: MemoryRestoreResult };
  /** Puts an item back under its own id. `POST /v1/workspaces/{workspace_id}/trash/{trash_id}/restore` */
  restore_trash_item: { input: { workspace_id: string; trash_id: string; headers?: Record<string, string> }; answer: TrashRestoreResult };
  /** Resume recurring task. `POST /v1/recurring-tasks/{recurring_id}/resume` */
  resume_recurring_task: { input: { recurring_id: string; headers?: Record<string, string> }; answer: RecurringTask };
  /** Retracts an update: it leaves the default list and stays on record. `POST /v1/project-updates/{update_id}/retract` */
  retract_project_update: { input: { update_id: string; headers?: Record<string, string> }; answer: ProjectUpdate };
  /** Runs a failed job again (V0.11.246): its one file or the whole workspace; since V0.12.144 also a sync, or the passages of a workspace that have no search vector yet. `POST /v1/system/jobs/{job_id}/retry` */
  retry_job: { input: { job_id: string; headers?: Record<string, string> }; answer: IndexingJobStatus };
  /** Assign. `PUT /v1/workspaces/{workspace_id}/review-assignment` */
  review_ownership_assign: { input: { workspace_id: string; body: AssignRequest; headers?: Record<string, string> }; answer: ReviewAssignmentView };
  /** Records that the item was reviewed now. `POST /v1/workspaces/{workspace_id}/review-assignment/complete` */
  review_ownership_complete: { input: { workspace_id: string; body: CompleteRequest; headers?: Record<string, string> }; answer: ReviewAssignmentView };
  /** Review queue. `GET /v1/workspaces/{workspace_id}/review` */
  review_queue: { input: { workspace_id: string; headers?: Record<string, string> }; answer: ReviewQueue };
  /** Withdraws a pending invitation; administrators of its target only. `DELETE /v1/invitations/{invitation_id}` */
  revoke_invitation: { input: { invitation_id: string; headers?: Record<string, string> }; answer: void };
  /** Revoke token. `DELETE /v1/profile/tokens/{token_id}` */
  revoke_token: { input: { token_id: string; headers?: Record<string, string> }; answer: void };
  /** Rotate secret. `POST /v1/outbound-endpoints/{endpoint_id}/secret` */
  rotate_secret: { input: { endpoint_id: string; headers?: Record<string, string> }; answer: SecretResponse };
  /** Runs a maintenance pass now, including the steps that normally run less often (retrying failed indexing, sweeping untracked files). `POST /v1/system/maintenance/run` */
  run_maintenance: { input: { headers?: Record<string, string> }; answer: MaintenanceStatus };
  /** Searches every question as the search page would and keeps the place of its file. `POST /v1/workspaces/{workspace_id}/search-checks/run` */
  run_search_checks: { input: { workspace_id: string; headers?: Record<string, string> }; answer: Array<SearchCheck> };
  /** Saves a template file as the next version of its id. `PUT /v1/organizations/{organization_id}/templates` */
  save_organization_template: { input: { organization_id: string; body: SaveOrganizationTemplate; headers?: Record<string, string> }; answer: OrganizationTemplateView };
  /** `PUT /v1/profile/ai-keys/{connection_id}`: tries the key at the provider and keeps it unless it is refused. `PUT /v1/profile/ai-keys/{connection_id}` */
  save_own_ai_key: { input: { connection_id: string; body: OwnKeyRequest; headers?: Record<string, string> }; answer: void };
  /** Searches every workspace the caller can read and merges what they find. `POST /v1/search` */
  search_all_workspaces: { input: { body: SearchAllRequest; headers?: Record<string, string> }; answer: CrossSearchResponse };
  /** How many results each value of a filter would give. `POST /v1/workspaces/{workspace_id}/search/counts` */
  search_counts: { input: { workspace_id: string; body: SearchWorkspaceRequest; headers?: Record<string, string> }; answer: SearchCounts };
  /** What the workspace searched for and did not find, for those who run it (V0.14.143). `GET /v1/workspaces/{workspace_id}/search/health` */
  search_health: { input: { workspace_id: string; headers?: Record<string, string> }; answer: SearchHealth };
  /** The caller's own recent and frequent searches. `GET /v1/workspaces/{workspace_id}/search/history` */
  search_history: { input: { workspace_id: string; headers?: Record<string, string> }; answer: SearchHistory };
  /** Search memory cards. `POST /v1/workspaces/{workspace_id}/memory-cards/search` */
  search_memory_cards: { input: { workspace_id: string; body: SearchMemoryCardsRequest; headers?: Record<string, string> }; answer: Array<MemoryCardSummary> };
  /** What kept a search from finding anything: the filters and words that, dropped alone, give results. `POST /v1/workspaces/{workspace_id}/search/obstacles` */
  search_obstacles: { input: { workspace_id: string; body: SearchWorkspaceRequest; headers?: Record<string, string> }; answer: SearchObstacles };
  /** Where code symbols are defined in the workspace's indexed code: names that contain `q`, exact matches first. `GET /v1/workspaces/{workspace_id}/symbols` */
  search_symbols: { input: { workspace_id: string; q?: string; headers?: Record<string, string> }; answer: Array<SymbolSearchResult> };
  /** Search workspace. `POST /v1/workspaces/{workspace_id}/search` */
  search_workspace: { input: { workspace_id: string; body: SearchWorkspaceRequest; headers?: Record<string, string> }; answer: Array<SearchResult> };
  /** Runs the destination's digests now, under the same once-a-day ledger as the scheduled pass. `POST /v1/chat-destinations/{id}/digest` */
  send_digest_now: { input: { id: string; headers?: Record<string, string> }; answer: DigestResult };
  /** Only the owner chooses the policy (a system administrator who is not the owner acts as an administrator here and is refused, see the access matrix test). `PUT /v1/workspaces/{workspace_id}/access-policy` */
  set_access_policy: { input: { workspace_id: string; body: AccessPolicyRequest; headers?: Record<string, string> }; answer: unknown };
  /** Set app admin. `PUT /v1/system/users/{user_id}/app-admin` */
  set_app_admin: { input: { user_id: string; body: SystemAdminRequest; headers?: Record<string, string> }; answer: void };
  /** A writer sets what a file says as a decision: its status, when it was decided and by whom. `PUT /v1/artifacts/{artifact_id}/decision` */
  set_artifact_decision: { input: { artifact_id: string; body: SetDecisionRequest; headers?: Record<string, string> }; answer: DecisionRecord };
  /** A writer says what kind of document a file is. `PUT /v1/artifacts/{artifact_id}/kind` */
  set_artifact_kind: { input: { artifact_id: string; body: SetArtifactKindRequest; headers?: Record<string, string> }; answer: ArtifactKind };
  /** Replaces the labels on a file (at most ten). `PUT /v1/artifacts/{artifact_id}/labels` */
  set_artifact_labels: { input: { artifact_id: string; body: SetTaskLabelsRequest; headers?: Record<string, string> }; answer: Array<TaskLabelTag> };
  /** Replaces the token. `PUT /v1/connectors/{source_id}/token` */
  set_connector_token: { input: { source_id: string; body: ConnectorTokenRequest; headers?: Record<string, string> }; answer: ConnectorSource };
  /** Set digest settings. `PUT /v1/workspaces/{workspace_id}/digests` */
  set_digest_settings: { input: { workspace_id: string; body: DigestSettingsRequest; headers?: Record<string, string> }; answer: DigestSettings };
  /** Gives a guest an end date, renews it, or removes it. `PUT /v1/workspaces/{workspace_id}/guests/{user_id}/expiry` */
  set_guest_expiry: { input: { workspace_id: string; user_id: string; body: GuestExpiryRequest; headers?: Record<string, string> }; answer: unknown };
  /** Set notification preference. `PUT /v1/profile/notification-preferences` */
  set_notification_preference: { input: { body: SetNotificationPreference; headers?: Record<string, string> }; answer: Array<NotificationPreference> };
  /** Hides the checklist for the caller, or brings it back. `PUT /v1/workspaces/{workspace_id}/onboarding` */
  set_onboarding_dismissed: { input: { workspace_id: string; body: DismissRequest; headers?: Record<string, string> }; answer: void };
  /** Turns independent review on or off. `PUT /v1/workspaces/{workspace_id}/approval-policy` */
  set_policy: { input: { workspace_id: string; body: Policy; headers?: Record<string, string> }; answer: Policy };
  /** Turns the mode on or off. `PUT /v1/system/read-only` */
  set_read_only: { input: { body: ReadOnlyRequest; headers?: Record<string, string> }; answer: ReadOnlyState };
  /** Replaces the deploy key (and, when given, the pinned host key) of an `ssh` repository. `PUT /v1/repositories/{source_id}/deploy-key` */
  set_repository_deploy_key: { input: { source_id: string; body: RepositoryDeployKeyRequest; headers?: Record<string, string> }; answer: RepoSource };
  /** Replaces the token of a remote repository. `PUT /v1/repositories/{source_id}/token` */
  set_repository_token: { input: { source_id: string; body: RepositoryTokenRequest; headers?: Record<string, string> }; answer: RepoSource };
  /** Set saved search sharing. `PUT /v1/saved-searches/{search_id}/sharing` */
  set_saved_search_sharing: { input: { search_id: string; body: ShareSavedSearchRequest; headers?: Record<string, string> }; answer: SavedSearch };
  /** Turns the caller's own alert on a saved search on or off. `PUT /v1/saved-searches/{search_id}/alert` */
  set_search_alert: { input: { search_id: string; body: SearchAlertRequest; headers?: Record<string, string> }; answer: void };
  /** Set system admin. `PUT /v1/system/users/{user_id}/system-admin` */
  set_system_admin: { input: { user_id: string; body: SystemAdminRequest; headers?: Record<string, string> }; answer: void };
  /** Replaces the labels on a task (at most ten). `PUT /v1/tasks/{task_id}/labels` */
  set_task_labels: { input: { task_id: string; body: SetTaskLabelsRequest; headers?: Record<string, string> }; answer: Array<TaskLabelTag> };
  /** Set task view sharing. `PUT /v1/task-views/{view_id}/sharing` */
  set_task_view_sharing: { input: { view_id: string; body: SetViewSharingRequest; headers?: Record<string, string> }; answer: TaskView };
  /** Follow a task (`watching`), stop the optional notices (`muted`) or go back to the default (`default`). `PUT /v1/tasks/{task_id}/watch` */
  set_task_watch: { input: { task_id: string; body: SetTaskWatchRequest; headers?: Record<string, string> }; answer: TaskWatch };
  /** Limits a token you own to chosen workspaces, replacing an earlier choice. `PUT /v1/profile/tokens/{token_id}/workspaces` */
  set_token_workspaces: { input: { token_id: string; body: TokenWorkspacesRequest; headers?: Record<string, string> }; answer: void };
  /** Archives a workspace (kept whole, read-only) or restores it. `PUT /v1/workspaces/{workspace_id}/archive` */
  set_workspace_archived: { input: { workspace_id: string; body: ArchiveWorkspaceRequest; headers?: Record<string, string> }; answer: ArchiveWorkspaceResponse };
  /** The statements that took the most time today, without their values (V0.12.189). `GET /v1/system/slow-statements` */
  slow_statements: { input: { headers?: Record<string, string> }; answer: Array<SlowStatement> };
  /** Hides an item from the caller's review list until a date (V0.3.10). `PUT /v1/workspaces/{workspace_id}/review/snoozes` */
  snooze_review_item: { input: { workspace_id: string; body: SnoozeRequest; headers?: Record<string, string> }; answer: void };
  /** Stop embedding. `PUT /v1/workspaces/{workspace_id}/embedding` */
  stop_embedding: { input: { workspace_id: string; body: StopEmbeddingRequest; headers?: Record<string, string> }; answer: EmbeddingProgress };
  /** Stop recurring task. `POST /v1/recurring-tasks/{recurring_id}/stop` */
  stop_recurring_task: { input: { recurring_id: string; headers?: Record<string, string> }; answer: RecurringTask };
  /** Sends a question or a result to the people who can improve the evidence. `POST /v1/workspaces/{workspace_id}/search-feedback` */
  submit_search_feedback: { input: { workspace_id: string; body: SubmitFeedback; headers?: Record<string, string> }; answer: SearchFeedback };
  /** Proposes terms from the approved brief's vocabulary and from memory cards titled like a name. `POST /v1/workspaces/{workspace_id}/glossary/suggest` */
  suggest_glossary_terms: { input: { workspace_id: string; headers?: Record<string, string> }; answer: Array<GlossaryTerm> };
  /** Suggestions for an `@mention` in a comment: members of this workspace only, for the people who can comment, a few at a time. `GET /v1/workspaces/{workspace_id}/mention-suggestions` */
  suggest_mentions: { input: { workspace_id: string; q?: string; headers?: Record<string, string> }; answer: Array<SharedUser> };
  /** What to try when a search finds nothing: the closest file or symbol name in the workspace. `GET /v1/workspaces/{workspace_id}/search/suggestion` */
  suggest_search: { input: { workspace_id: string; q?: string; headers?: Record<string, string> }; answer: SearchSuggestion };
  /** Generates and keeps an AI summary of the repository. `POST /v1/repositories/{source_id}/summary` */
  summarize_repository: { input: { source_id: string; headers?: Record<string, string> }; answer: RepoSummary };
  /** Support bundle. `GET /v1/system/support-bundle` */
  support_bundle: { input: { headers?: Record<string, string> }; answer: Response };
  /** The files that name a symbol outside its definition, with their first lines that do. `GET /v1/workspaces/{workspace_id}/symbols/usages` */
  symbol_usages: { input: { workspace_id: string; q?: string; headers?: Record<string, string> }; answer: Array<SymbolUsage> };
  /** Sync connector. `POST /v1/connectors/{source_id}/sync` */
  sync_connector: { input: { source_id: string; headers?: Record<string, string> }; answer: ConnectorSyncResponse };
  /** Sync repository. `POST /v1/repositories/{source_id}/sync` */
  sync_repository: { input: { source_id: string; headers?: Record<string, string> }; answer: RepositorySyncResponse };
  /** Get settings. `GET /v1/system/settings` */
  system_get_settings: { input: { headers?: Record<string, string> }; answer: OrganizationCairnSettings };
  /** Jobs. `GET /v1/system/jobs` */
  system_jobs: { input: { status?: string | null; limit?: number | null; cursor?: string | null; headers?: Record<string, string> }; answer: Array<SystemJob> };
  /** Logs. `GET /v1/system/logs` */
  system_logs: { input: { level?: string | null; audit?: boolean; category?: string | null; workspace?: string | null; q?: string | null; after?: number | null; limit?: number | null; day?: string | null; headers?: Record<string, string> }; answer: LogsResponse };
  /** The System counters in OpenMetrics text, for a monitoring system to scrape. `GET /v1/system/metrics` */
  system_metrics: { input: { headers?: Record<string, string> }; answer: Response };
  /** Overview. `GET /v1/system/overview` */
  system_overview: { input: { headers?: Record<string, string> }; answer: Response };
  /** Update settings. `PUT /v1/system/settings` */
  system_update_settings: { input: { body: SettingsRequest; headers?: Record<string, string> }; answer: OrganizationCairnSettings };
  /** CAIRN's usage and health (V0.9.102) over 7 or 30 days: runs, tokens, failures, fallbacks, steps and time for each organization, workspace and model. `GET /v1/system/usage` */
  system_usage: { input: { days?: number | null; headers?: Record<string, string> }; answer: UsageView };
  /** A template of the catalogue as a person looks at it before choosing it (V0.2.177): what it arranges and names. `GET /v1/templates/{template_id}` */
  template_detail: { input: { template_id: string; headers?: Record<string, string> }; answer: TemplateDetail };
  /** Sends a short test message (no workspace content) so an administrator can see it arrive. `POST /v1/chat-destinations/{id}/test` */
  test_destination: { input: { id: string; headers?: Record<string, string> }; answer: TestResult };
  /** Queues a `ping` for one endpoint so its owner can see a delivery arrive. `POST /v1/outbound-endpoints/{endpoint_id}/test` */
  test_endpoint: { input: { endpoint_id: string; headers?: Record<string, string> }; answer: TestQueued };
  /** Queues a test mail to the caller, or to the address given, and answers at once: the result is on the outbox entry. `POST /v1/system/mail/test` */
  test_mail: { input: { body?: TestMailRequest; headers?: Record<string, string> }; answer: MailOutboxEntry };
  /** Toggle task checklist item. `PUT /v1/task-checklist/{item_id}` */
  toggle_task_checklist_item: { input: { item_id: string; body: ToggleChecklistItemRequest; headers?: Record<string, string> }; answer: TaskChecklistItem };
  /** Every live token on the server with its owner, scope, expiry, last use and workspaces: the access inventory. `GET /v1/system/tokens` */
  token_inventory: { input: { headers?: Record<string, string> }; answer: unknown };
  /** Hands an organization to another member. `POST /v1/organizations/{organization_id}/transfer-ownership` */
  transfer_organization_ownership: { input: { organization_id: string; body: TransferOwnershipRequest; headers?: Record<string, string> }; answer: void };
  /** Hands a workspace to another member. `POST /v1/workspaces/{workspace_id}/transfer-ownership` */
  transfer_workspace_ownership: { input: { workspace_id: string; body: TransferOwnershipRequest; headers?: Record<string, string> }; answer: void };
  /** Lifts a sign-in lockout of a user's account, from every address. `POST /v1/system/users/{user_id}/unlock` */
  unlock_user: { input: { user_id: string; headers?: Record<string, string> }; answer: unknown };
  /** Update artifact. `PUT /v1/artifacts/{artifact_id}` */
  update_artifact: { input: { artifact_id: string; body: UpdateArtifactRequest; headers?: Record<string, string> }; answer: ArtifactSummary };
  /** Update artifact comment. `PUT /v1/comments/{comment_id}` */
  update_artifact_comment: { input: { comment_id: string; body: SaveArtifactCommentRequest; headers?: Record<string, string> }; answer: ArtifactComment };
  /** Update artifact lifecycle. `PUT /v1/artifacts/{artifact_id}/lifecycle` */
  update_artifact_lifecycle: { input: { artifact_id: string; body: SaveArtifactLifecycleRequest; headers?: Record<string, string> }; answer: ArtifactLifecycle };
  /** Update collaboration task. `PUT /v1/tasks/{task_id}` */
  update_collaboration_task: { input: { task_id: string; body: SaveCollaborationTaskRequest; headers?: Record<string, string> }; answer: CollaborationTask };
  /** Update destination. `PUT /v1/chat-destinations/{id}` */
  update_destination: { input: { id: string; body: DestinationUpdate; headers?: Record<string, string> }; answer: ChatDestination };
  /** Update endpoint. `PUT /v1/outbound-endpoints/{endpoint_id}` */
  update_endpoint: { input: { endpoint_id: string; body: EndpointUpdate; headers?: Record<string, string> }; answer: OutboundEndpoint };
  /** Update index exclusions. `PUT /v1/workspaces/{workspace_id}/index-exclusions` */
  update_index_exclusions: { input: { workspace_id: string; body: UpdateIndexExclusionsRequest; headers?: Record<string, string> }; answer: IndexExclusionsView };
  /** Update memory card. `PUT /v1/memory-cards/{card_id}` */
  update_memory_card: { input: { card_id: string; body: UpdateMemoryCardBody; headers?: Record<string, string> }; answer: MemoryCard };
  /** Update milestone. `PUT /v1/milestones/{milestone_id}` */
  update_milestone: { input: { milestone_id: string; body: SaveMilestoneRequest; headers?: Record<string, string> }; answer: Milestone };
  /** Update organization. `PUT /v1/organizations/{organization_id}` */
  update_organization: { input: { organization_id: string; body: UpdateOrganizationRequest; headers?: Record<string, string> }; answer: Organization };
  /** Update profile. `PUT /v1/profile` */
  update_profile: { input: { body: UpdateProfileRequest; headers?: Record<string, string> }; answer: SharedUser };
  /** Update project. `PUT /v1/projects/{project_id}` */
  update_project: { input: { project_id: string; body: SaveProjectRequest; headers?: Record<string, string> }; answer: Project };
  /** Update recurring task. `PUT /v1/recurring-tasks/{recurring_id}` */
  update_recurring_task: { input: { recurring_id: string; body: SaveRecurringTaskRequest; headers?: Record<string, string> }; answer: RecurringTask };
  /** Update repository. `PUT /v1/repositories/{source_id}` */
  update_repository: { input: { source_id: string; body: UpdateRepositoryRequest; headers?: Record<string, string> }; answer: RepoSource };
  /** Update search language. `PUT /v1/workspaces/{workspace_id}/search-language` */
  update_search_language: { input: { workspace_id: string; body: UpdateSearchLanguageRequest; headers?: Record<string, string> }; answer: SearchLanguageView };
  /** Update task comment. `PUT /v1/task-comments/{comment_id}` */
  update_task_comment: { input: { comment_id: string; body: SaveTaskCommentRequest; headers?: Record<string, string> }; answer: TaskComment };
  /** Update task label. `PUT /v1/task-labels/{label_id}` */
  update_task_label: { input: { label_id: string; body: SaveTaskLabelRequest; headers?: Record<string, string> }; answer: TaskLabel };
  /** Update task view. `PUT /v1/task-views/{view_id}` */
  update_task_view: { input: { view_id: string; body: SaveTaskViewRequest; headers?: Record<string, string> }; answer: TaskView };
  /** Update text recognition. `PUT /v1/workspaces/{workspace_id}/text-recognition` */
  update_text_recognition: { input: { workspace_id: string; body: UpdateTextRecognitionRequest; headers?: Record<string, string> }; answer: TextRecognitionView };
  /** Update workflow state. `PUT /v1/workflow-states/{state_id}` */
  update_workflow_state: { input: { state_id: string; body: SaveWorkflowStateRequest; headers?: Record<string, string> }; answer: WorkflowState };
  /** Update workspace. `PUT /v1/workspaces/{workspace_id}` */
  update_workspace: { input: { workspace_id: string; body: UpdateWorkspaceRequest; headers?: Record<string, string> }; answer: Workspace };
  /** Chooses the main colour of the workspace, applied to its highlights. `PUT /v1/workspaces/{workspace_id}/color` */
  update_workspace_color: { input: { workspace_id: string; body: UpdateWorkspaceColorRequest; headers?: Record<string, string> }; answer: WorkspaceColorResponse };
  /** Chooses the icon shown for the workspace. `PUT /v1/workspaces/{workspace_id}/icon` */
  update_workspace_icon: { input: { workspace_id: string; body: UpdateWorkspaceIconRequest; headers?: Record<string, string> }; answer: WorkspaceIconResponse };
  /** Chooses the workspace's template, or returns it to the default. `PUT /v1/workspaces/{workspace_id}/template` */
  update_workspace_template: { input: { workspace_id: string; body: UpdateWorkspaceTemplateRequest; headers?: Record<string, string> }; answer: WorkspaceTemplateView };
  /** Upload artifact. `POST /v1/workspaces/{workspace_id}/artifacts/upload` */
  upload_artifact: { input: { workspace_id: string; body: Blob | Uint8Array<ArrayBuffer>; idempotency_key?: string; headers?: Record<string, string> }; answer: SharedArtifactSummary };
  /** Uploads a new version of a file into the same artifact. `POST /v1/artifacts/{artifact_id}/versions` */
  upload_artifact_version: { input: { artifact_id: string; body: Blob | Uint8Array<ArrayBuffer>; idempotency_key?: string; headers?: Record<string, string> }; answer: SharedArtifactSummary };
  /** Adds the next part. `PUT /v1/workspaces/{workspace_id}/uploads/{upload_id}` */
  upload_part: { input: { workspace_id: string; upload_id: string; offset: number; body: Blob | Uint8Array<ArrayBuffer>; headers?: Record<string, string> }; answer: UploadProgress };
  /** Upload progress. `GET /v1/workspaces/{workspace_id}/uploads/{upload_id}` */
  upload_progress: { input: { workspace_id: string; upload_id: string; headers?: Record<string, string> }; answer: UploadProgress };
  /** Upsert organization member. `PUT /v1/organizations/{organization_id}/members` */
  upsert_organization_member: { input: { organization_id: string; body: UpsertOrganizationMemberRequest; headers?: Record<string, string> }; answer: OrganizationMember };
  /** Upsert workspace member. `PUT /v1/workspaces/{workspace_id}/members` */
  upsert_workspace_member: { input: { workspace_id: string; body: UpsertWorkspaceMemberRequest; headers?: Record<string, string> }; answer: WorkspaceMember };
  /** `GET /v1/system/audit/verify`: walks the hash chain of the audit trail and says the first place it does not hold (V0.11.38). `GET /v1/system/audit/verify` */
  verify_audit: { input: { headers?: Record<string, string> }; answer: AuditVerification };
  /** Workspace activity calendar. `GET /v1/workspaces/{workspace_id}/activity/calendar` */
  workspace_activity_calendar: { input: { workspace_id: string; headers?: Record<string, string> }; answer: WorkspaceActivityCalendarResponse };
  /** Workspace capabilities. `GET /v1/workspaces/{workspace_id}/capabilities` */
  workspace_capabilities: { input: { workspace_id: string; headers?: Record<string, string> }; answer: WorkspaceCapabilities };
  /** What changed in a workspace since a cursor: files, memory cards, tasks and projects, each once with its last change, and what was removed. `GET /v1/workspaces/{workspace_id}/changes` */
  workspace_changes: { input: { workspace_id: string; cursor?: string | null; limit?: number | null; headers?: Record<string, string> }; answer: WorkspaceChanges };
  /** Workspace connections. `GET /v1/workspaces/{workspace_id}/connections` */
  workspace_connections: { input: { workspace_id: string; kind: string; id: string; headers?: Record<string, string> }; answer: Array<Connection> };
  /** The decisions of a workspace, each with its status, who decided, what it replaced and what names it (V0.11.297). `GET /v1/workspaces/{workspace_id}/decisions` */
  workspace_decisions: { input: { workspace_id: string; limit?: number | null; cursor?: string | null; headers?: Record<string, string> }; answer: Array<DecisionEntry> };
  /** Workspace health. `GET /v1/workspaces/{workspace_id}/health` */
  workspace_health: { input: { workspace_id: string; headers?: Record<string, string> }; answer: WorkspaceHealth };
  /** Workspace knowledge map. `GET /v1/workspaces/{workspace_id}/knowledge-map` */
  workspace_knowledge_map: { input: { workspace_id: string; headers?: Record<string, string> }; answer: KnowledgeMap };
  /** Workspace metrics. `GET /v1/workspaces/{workspace_id}/metrics` */
  workspace_metrics: { input: { workspace_id: string; headers?: Record<string, string> }; answer: WorkspaceMetricsResponse };
  /** Workspace overview. `GET /v1/workspaces/{workspace_id}/overview` */
  workspace_overview: { input: { workspace_id: string; headers?: Record<string, string> }; answer: WorkspaceOverview };
  /** The template the workspace uses and where it came from. `GET /v1/workspaces/{workspace_id}/template` */
  workspace_template: { input: { workspace_id: string; headers?: Record<string, string> }; answer: WorkspaceTemplateView };
}

const ROUTES: { [Name in keyof Operations]: [method: string, path: string, query: string[]] } = {
  accept_invitation: ["POST", "/v1/invitations/accept", []],
  add_project_reference: ["POST", "/v1/projects/{project_id}/references", []],
  add_search_check: ["POST", "/v1/workspaces/{workspace_id}/search-checks", []],
  add_search_pin: ["POST", "/v1/workspaces/{workspace_id}/search-pins", []],
  add_task_comment: ["POST", "/v1/tasks/{task_id}/comments", []],
  add_task_dependency: ["POST", "/v1/tasks/{task_id}/dependencies", []],
  add_task_reference: ["POST", "/v1/tasks/{task_id}/references", []],
  add_typed_link: ["POST", "/v1/workspaces/{workspace_id}/typed-links", []],
  admin_reset: ["POST", "/v1/system/users/{user_id}/mfa-reset", []],
  admin_revoke_token: ["DELETE", "/v1/system/tokens/{token_id}", []],
  anonymize_user: ["POST", "/v1/system/users/{user_id}/anonymize", []],
  apply_health_action: ["POST", "/v1/workspaces/{workspace_id}/health/actions", []],
  approvals_approve: ["POST", "/v1/memory-cards/{card_id}/approval", []],
  approvals_status: ["GET", "/v1/memory-cards/{card_id}/approval", []],
  approvals_withdraw: ["DELETE", "/v1/memory-cards/{card_id}/approval", []],
  approve_glossary_term: ["POST", "/v1/workspaces/{workspace_id}/glossary/{term_id}/approve", []],
  archive_project: ["POST", "/v1/projects/{project_id}/archive", []],
  artifact_document_preview: ["GET", "/v1/artifacts/{artifact_id}/document-preview", []],
  artifact_table_rows: ["GET", "/v1/artifacts/{artifact_id}/table-rows", ["sheet","offset","sort","descending","filter"]],
  ask_workspace: ["POST", "/v1/workspaces/{workspace_id}/ask", []],
  audit_events: ["GET", "/v1/system/audit", ["limit"]],
  backup_create: ["POST", "/v1/system/backups", []],
  backup_delete: ["DELETE", "/v1/system/backups/{name}", []],
  backup_list: ["GET", "/v1/system/backups", []],
  backup_reseal: ["POST", "/v1/system/backups/{name}/reseal", []],
  backup_restore: ["POST", "/v1/system/backups/{name}/restore", []],
  begin_upload: ["POST", "/v1/workspaces/{workspace_id}/uploads", []],
  bring_back_review_item: ["DELETE", "/v1/workspaces/{workspace_id}/review/snoozes", ["kind","id"]],
  bulk_artifacts: ["POST", "/v1/workspaces/{workspace_id}/artifacts/bulk", []],
  bulk_read: ["POST", "/v1/workspaces/{workspace_id}/bulk-read", []],
  bulk_update_tasks: ["POST", "/v1/workspaces/{workspace_id}/tasks/bulk", []],
  cancel_job: ["POST", "/v1/jobs/{job_id}/cancel", []],
  cancel_upload: ["DELETE", "/v1/workspaces/{workspace_id}/uploads/{upload_id}", []],
  card_changes: ["GET", "/v1/memory-cards/{card_id}/changes", []],
  change_artifact: ["PATCH", "/v1/artifacts/{artifact_id}", []],
  change_memory_card: ["PATCH", "/v1/memory-cards/{card_id}", []],
  change_project: ["PATCH", "/v1/projects/{project_id}", []],
  change_task: ["PATCH", "/v1/tasks/{task_id}", []],
  check_connector: ["POST", "/v1/workspaces/{workspace_id}/connectors/check", []],
  check_repository: ["POST", "/v1/workspaces/{workspace_id}/repositories/check", []],
  cited_source: ["GET", "/v1/memory-cards/{card_id}/revisions/{revision}/source", ["index"]],
  clean_up_workspace: ["POST", "/v1/workspaces/{workspace_id}/cleanup", []],
  clear_repository_token: ["DELETE", "/v1/repositories/{source_id}/token", []],
  clear_search_history: ["DELETE", "/v1/workspaces/{workspace_id}/search/history", []],
  compare_artifact_versions: ["GET", "/v1/artifacts/{artifact_id}/compare", ["from","to"]],
  compare_revisions: ["GET", "/v1/memory-cards/{card_id}/revisions/compare", ["from","to"]],
  complete_milestone: ["POST", "/v1/milestones/{milestone_id}/complete", []],
  connect_connector: ["POST", "/v1/workspaces/{workspace_id}/connectors", []],
  connect_repository: ["POST", "/v1/workspaces/{workspace_id}/repositories", []],
  copy_now: ["POST", "/v1/system/backups/copy", []],
  create_artifact_comment: ["POST", "/v1/artifacts/{artifact_id}/comments", []],
  create_collaboration_task: ["POST", "/v1/workspaces/{workspace_id}/tasks", []],
  create_connector_webhook: ["POST", "/v1/connectors/{source_id}/webhook", []],
  create_destination: ["POST", "/v1/workspaces/{workspace_id}/chat-destinations", []],
  create_endpoint: ["POST", "/v1/workspaces/{workspace_id}/outbound-endpoints", []],
  create_folder: ["POST", "/v1/workspaces/{workspace_id}/folders", []],
  create_follow_up: ["POST", "/v1/artifacts/{artifact_id}/follow-up", []],
  create_glossary_term: ["POST", "/v1/workspaces/{workspace_id}/glossary", []],
  create_memory_card: ["POST", "/v1/workspaces/{workspace_id}/memory-cards", []],
  create_milestone: ["POST", "/v1/projects/{project_id}/milestones", []],
  create_organization: ["POST", "/v1/organizations", []],
  create_organization_invitation: ["POST", "/v1/organizations/{organization_id}/invitations", []],
  create_project: ["POST", "/v1/workspaces/{workspace_id}/projects", []],
  create_recurring_task: ["POST", "/v1/workspaces/{workspace_id}/recurring-tasks", []],
  create_repository_webhook: ["POST", "/v1/repositories/{source_id}/webhook", []],
  create_saved_search: ["POST", "/v1/workspaces/{workspace_id}/saved-searches", []],
  create_service_account: ["POST", "/v1/system/service-accounts", []],
  create_service_token: ["POST", "/v1/system/service-accounts/{user_id}/tokens", []],
  create_task_checklist_item: ["POST", "/v1/tasks/{task_id}/checklist", []],
  create_task_label: ["POST", "/v1/workspaces/{workspace_id}/task-labels", []],
  create_task_view: ["POST", "/v1/workspaces/{workspace_id}/task-views", []],
  create_text_artifact: ["POST", "/v1/workspaces/{workspace_id}/artifacts/text", []],
  create_token: ["POST", "/v1/profile/tokens", []],
  create_workflow_state: ["POST", "/v1/workspaces/{workspace_id}/workflow/states", []],
  create_workspace: ["POST", "/v1/workspaces", []],
  create_workspace_invitation: ["POST", "/v1/workspaces/{workspace_id}/invitations", []],
  deactivate_user: ["POST", "/v1/system/users/{user_id}/deactivate", []],
  delete_artifact: ["DELETE", "/v1/artifacts/{artifact_id}", []],
  delete_artifact_comment: ["DELETE", "/v1/comments/{comment_id}", []],
  delete_collaboration_task: ["DELETE", "/v1/tasks/{task_id}", []],
  delete_connector: ["DELETE", "/v1/connectors/{source_id}", []],
  delete_connector_webhook: ["DELETE", "/v1/connectors/{source_id}/webhook", []],
  delete_destination: ["DELETE", "/v1/chat-destinations/{id}", []],
  delete_endpoint: ["DELETE", "/v1/outbound-endpoints/{endpoint_id}", []],
  delete_memory_card: ["DELETE", "/v1/memory-cards/{card_id}", []],
  delete_milestone: ["DELETE", "/v1/milestones/{milestone_id}", []],
  delete_repository: ["DELETE", "/v1/repositories/{source_id}", []],
  delete_repository_webhook: ["DELETE", "/v1/repositories/{source_id}/webhook", []],
  delete_saved_search: ["DELETE", "/v1/saved-searches/{search_id}", []],
  delete_search_check: ["DELETE", "/v1/workspaces/{workspace_id}/search-checks/{check_id}", []],
  delete_search_pin: ["DELETE", "/v1/workspaces/{workspace_id}/search-pins/{pin_id}", []],
  delete_task_checklist_item: ["DELETE", "/v1/task-checklist/{item_id}", []],
  delete_task_comment: ["DELETE", "/v1/task-comments/{comment_id}", []],
  delete_task_label: ["DELETE", "/v1/task-labels/{label_id}", []],
  delete_task_view: ["DELETE", "/v1/task-views/{view_id}", []],
  delete_workflow_state: ["DELETE", "/v1/workflow-states/{state_id}", ["move_to"]],
  delete_workspace: ["DELETE", "/v1/workspaces/{workspace_id}", []],
  download_artifact_file: ["GET", "/v1/artifacts/{artifact_id}/file", []],
  download_log_file: ["GET", "/v1/system/logs/files/{day}", []],
  effective_access: ["GET", "/v1/workspaces/{workspace_id}/effective-access", []],
  end_user_sessions: ["POST", "/v1/system/users/{user_id}/sessions/end", []],
  export_audit: ["GET", "/v1/system/audit/export", ["format","from","to","scope"]],
  export_memory_card: ["GET", "/v1/memory-cards/{card_id}/export", []],
  export_my_data: ["GET", "/v1/me/export", []],
  export_tasks_csv: ["GET", "/v1/workspaces/{workspace_id}/tasks/export.csv", ["view","project_id","milestone_id","assignee","priority","status","label","state","due_before","due_after","overdue","q","sort","limit","offset","column_limit"]],
  export_workspace: ["GET", "/v1/workspaces/{workspace_id}/export", []],
  export_workspace_template: ["GET", "/v1/workspaces/{workspace_id}/template/file", ["id","name"]],
  finish_upload: ["POST", "/v1/workspaces/{workspace_id}/uploads/{upload_id}/finish", []],
  get_access_policy: ["GET", "/v1/workspaces/{workspace_id}/access-policy", []],
  get_artifact: ["GET", "/v1/artifacts/{artifact_id}", []],
  get_artifact_at_commit: ["GET", "/v1/artifacts/{artifact_id}/at/{commit}", []],
  get_artifact_code_owners: ["GET", "/v1/artifacts/{artifact_id}/code-owners", []],
  get_artifact_decision: ["GET", "/v1/artifacts/{artifact_id}/decision", []],
  get_artifact_kind: ["GET", "/v1/artifacts/{artifact_id}/kind", []],
  get_artifact_labels: ["GET", "/v1/artifacts/{artifact_id}/labels", []],
  get_artifact_lifecycle: ["GET", "/v1/artifacts/{artifact_id}/lifecycle", []],
  get_artifact_mentions: ["GET", "/v1/artifacts/{artifact_id}/mentions", []],
  get_artifact_version_text: ["GET", "/v1/artifacts/{artifact_id}/versions/{version}", []],
  get_assignment: ["GET", "/v1/workspaces/{workspace_id}/review-assignment", ["kind","id"]],
  get_collaboration_task: ["GET", "/v1/tasks/{task_id}", []],
  get_connector: ["GET", "/v1/connectors/{source_id}", []],
  get_digest_settings: ["GET", "/v1/workspaces/{workspace_id}/digests", []],
  get_embedding_progress: ["GET", "/v1/workspaces/{workspace_id}/embedding", []],
  get_file_digest: ["GET", "/v1/artifacts/{artifact_id}/digest", []],
  get_folder_digest: ["GET", "/v1/workspaces/{workspace_id}/folders/{folder_id}/digest", []],
  get_index_exclusions: ["GET", "/v1/workspaces/{workspace_id}/index-exclusions", []],
  get_job: ["GET", "/v1/jobs/{job_id}", []],
  get_mail: ["GET", "/v1/system/mail", ["limit"]],
  get_maintenance: ["GET", "/v1/system/maintenance", []],
  get_memory_card: ["GET", "/v1/memory-cards/{card_id}", []],
  get_milestone: ["GET", "/v1/milestones/{milestone_id}", []],
  get_notification_preferences: ["GET", "/v1/profile/notification-preferences", []],
  get_onboarding: ["GET", "/v1/workspaces/{workspace_id}/onboarding", []],
  get_policy: ["GET", "/v1/workspaces/{workspace_id}/approval-policy", []],
  get_profile: ["GET", "/v1/profile", []],
  get_project: ["GET", "/v1/projects/{project_id}", []],
  get_project_brief: ["GET", "/v1/projects/{project_id}/brief", []],
  get_project_update: ["GET", "/v1/project-updates/{update_id}", []],
  get_project_update_draft: ["GET", "/v1/projects/{project_id}/update-draft", []],
  get_recurring_task: ["GET", "/v1/recurring-tasks/{recurring_id}", []],
  get_repository: ["GET", "/v1/repositories/{source_id}", []],
  get_repository_detail: ["GET", "/v1/repositories/{source_id}/detail", []],
  get_retrieval_facets: ["GET", "/v1/workspaces/{workspace_id}/retrieval-facets", []],
  get_search_language: ["GET", "/v1/workspaces/{workspace_id}/search-language", []],
  get_task_board: ["GET", "/v1/workspaces/{workspace_id}/task-board", ["view","project_id","milestone_id","assignee","priority","status","label","state","due_before","due_after","overdue","q","sort","limit","offset","column_limit"]],
  get_task_detail: ["GET", "/v1/workspaces/{workspace_id}/tasks/{task_ref}", []],
  get_task_watch: ["GET", "/v1/tasks/{task_id}/watch", []],
  get_text_recognition: ["GET", "/v1/workspaces/{workspace_id}/text-recognition", []],
  get_workflow: ["GET", "/v1/workspaces/{workspace_id}/workflow", []],
  health: ["GET", "/health", []],
  import_job: ["GET", "/v1/workspaces/import/jobs/{job_id}", []],
  import_tasks_csv: ["POST", "/v1/workspaces/{workspace_id}/tasks/import", []],
  import_workspace: ["POST", "/v1/workspaces/import", ["organization_id","workspace_id","dry_run","name","background"]],
  index_artifact: ["POST", "/v1/artifacts/{artifact_id}/index", []],
  index_workspace: ["POST", "/v1/workspaces/{workspace_id}/index", []],
  issue_password_reset: ["POST", "/v1/system/users/{user_id}/password-reset", []],
  list_archive: ["GET", "/v1/artifacts/{artifact_id}/archive", []],
  list_artifact_chunks: ["GET", "/v1/artifacts/{artifact_id}/chunks", ["limit","cursor"]],
  list_artifact_comments: ["GET", "/v1/artifacts/{artifact_id}/comments", ["limit","cursor"]],
  list_artifact_index_failures: ["GET", "/v1/workspaces/{workspace_id}/artifacts/index-failures", []],
  list_artifact_lifecycle_events: ["GET", "/v1/artifacts/{artifact_id}/lifecycle/history", []],
  list_artifact_versions: ["GET", "/v1/artifacts/{artifact_id}/versions", []],
  list_artifacts: ["GET", "/v1/workspaces/{workspace_id}/artifacts", ["limit","offset","cursor"]],
  list_child_tasks: ["GET", "/v1/tasks/{task_id}/children", []],
  list_collaboration_tasks: ["GET", "/v1/workspaces/{workspace_id}/tasks", ["label","limit","cursor"]],
  list_connector_webhook_deliveries: ["GET", "/v1/connectors/{source_id}/webhook/deliveries", []],
  list_connectors: ["GET", "/v1/workspaces/{workspace_id}/connectors", []],
  list_deliveries: ["GET", "/v1/outbound-endpoints/{endpoint_id}/deliveries", ["limit"]],
  list_destinations: ["GET", "/v1/workspaces/{workspace_id}/chat-destinations", []],
  list_endpoints: ["GET", "/v1/workspaces/{workspace_id}/outbound-endpoints", []],
  list_folders: ["GET", "/v1/workspaces/{workspace_id}/folders", ["limit","cursor"]],
  list_follow_ups: ["GET", "/v1/artifacts/{artifact_id}/follow-ups", []],
  list_glossary: ["GET", "/v1/workspaces/{workspace_id}/glossary", ["limit","cursor"]],
  list_guests: ["GET", "/v1/workspaces/{workspace_id}/guests", []],
  list_memory_cards: ["GET", "/v1/workspaces/{workspace_id}/memory-cards", ["limit","cursor"]],
  list_milestones: ["GET", "/v1/projects/{project_id}/milestones", []],
  list_names_in_files: ["GET", "/v1/workspaces/{workspace_id}/names", []],
  list_notifications: ["GET", "/v1/notifications", []],
  list_organization_invitations: ["GET", "/v1/organizations/{organization_id}/invitations", []],
  list_organization_members: ["GET", "/v1/organizations/{organization_id}/members", ["limit","cursor"]],
  list_organization_templates: ["GET", "/v1/organizations/{organization_id}/templates", []],
  list_organizations: ["GET", "/v1/organizations", []],
  list_outbox: ["GET", "/v1/system/mail/outbox", ["limit"]],
  list_own_ai_keys: ["GET", "/v1/profile/ai-keys", []],
  list_profile_tasks: ["GET", "/v1/profile/tasks", []],
  list_project_updates: ["GET", "/v1/projects/{project_id}/updates", ["include"]],
  list_projects: ["GET", "/v1/workspaces/{workspace_id}/projects", ["status","limit","cursor"]],
  list_projects_citing: ["GET", "/v1/workspaces/{workspace_id}/projects/citing", ["kind","target_id"]],
  list_recurring_tasks: ["GET", "/v1/workspaces/{workspace_id}/recurring-tasks", ["limit","cursor"]],
  list_related_items: ["GET", "/v1/artifacts/{artifact_id}/related", []],
  list_repositories: ["GET", "/v1/workspaces/{workspace_id}/repositories", []],
  list_repository_files: ["GET", "/v1/repositories/{source_id}/files", ["limit","cursor"]],
  list_repository_webhook_deliveries: ["GET", "/v1/repositories/{source_id}/webhook/deliveries", []],
  list_revisions: ["GET", "/v1/memory-cards/{card_id}/revisions", ["limit","before"]],
  list_saved_searches: ["GET", "/v1/workspaces/{workspace_id}/saved-searches", []],
  list_search_alerts: ["GET", "/v1/workspaces/{workspace_id}/search-alerts", []],
  list_search_checks: ["GET", "/v1/workspaces/{workspace_id}/search-checks", []],
  list_search_feedback: ["GET", "/v1/workspaces/{workspace_id}/search-feedback", ["status"]],
  list_search_pins: ["GET", "/v1/workspaces/{workspace_id}/search-pins", ["q"]],
  list_task_checklist: ["GET", "/v1/tasks/{task_id}/checklist", []],
  list_task_comments: ["GET", "/v1/tasks/{task_id}/comments", ["limit","cursor"]],
  list_task_dependencies: ["GET", "/v1/tasks/{task_id}/dependencies", []],
  list_task_labels: ["GET", "/v1/workspaces/{workspace_id}/task-labels", []],
  list_task_page: ["GET", "/v1/workspaces/{workspace_id}/task-list", ["view","project_id","milestone_id","assignee","priority","status","label","state","due_before","due_after","overdue","q","sort","limit","offset","column_limit"]],
  list_task_references: ["GET", "/v1/tasks/{task_id}/references", []],
  list_task_views: ["GET", "/v1/workspaces/{workspace_id}/task-views", []],
  list_tasks_citing: ["GET", "/v1/workspaces/{workspace_id}/tasks/citing", ["kind","target_id"]],
  list_templates: ["GET", "/v1/templates", []],
  list_tokens: ["GET", "/v1/profile/tokens", []],
  list_trash: ["GET", "/v1/workspaces/{workspace_id}/trash", []],
  list_users: ["GET", "/v1/system/users", ["limit","cursor"]],
  list_workspace_activity: ["GET", "/v1/workspaces/{workspace_id}/activity", []],
  list_workspace_invitations: ["GET", "/v1/workspaces/{workspace_id}/invitations", []],
  list_workspace_jobs: ["GET", "/v1/workspaces/{workspace_id}/jobs", ["kind","status","limit","cursor"]],
  list_workspace_members: ["GET", "/v1/workspaces/{workspace_id}/members", ["limit","cursor"]],
  list_workspaces: ["GET", "/v1/workspaces", []],
  log_files: ["GET", "/v1/system/logs/files", []],
  login: ["POST", "/v1/auth/login", []],
  logout: ["POST", "/v1/auth/logout", []],
  logout_everywhere: ["POST", "/v1/auth/logout-all", []],
  mark_all_notifications_read: ["POST", "/v1/notifications/read-all", []],
  mark_notification_read: ["POST", "/v1/notifications/{notification_id}/read", []],
  mcp: ["POST", "/v1/mcp", []],
  merge_task_labels: ["POST", "/v1/task-labels/{label_id}/merge", []],
  move_artifact: ["PUT", "/v1/artifacts/{artifact_id}/folder", []],
  move_folder: ["POST", "/v1/workspaces/{workspace_id}/folders/{folder_id}/move", []],
  move_task: ["POST", "/v1/tasks/{task_id}/move", []],
  my_work: ["GET", "/v1/profile/work", []],
  offboard_user: ["POST", "/v1/system/users/{user_id}/offboard", []],
  offboarding_preview: ["GET", "/v1/system/users/{user_id}/offboarding", []],
  open_search_pin: ["POST", "/v1/workspaces/{workspace_id}/search-pins/{pin_id}/open", []],
  openapi: ["GET", "/v1/openapi.json", []],
  organization_overview: ["GET", "/v1/organizations/{organization_id}/overview", []],
  organization_template_versions: ["GET", "/v1/organizations/{organization_id}/templates/{template_id}/versions", []],
  pause_recurring_task: ["POST", "/v1/recurring-tasks/{recurring_id}/pause", []],
  preview_access_policy: ["POST", "/v1/workspaces/{workspace_id}/access-policy/preview", []],
  preview_archive_entry: ["GET", "/v1/artifacts/{artifact_id}/archive-entry", ["name"]],
  preview_folder_move: ["GET", "/v1/workspaces/{workspace_id}/folders/{folder_id}/move-preview", ["parent_id"]],
  preview_invitation: ["POST", "/v1/invitations/preview", []],
  public_preview: ["GET", "/v1/publications/{id}/public-preview", []],
  publications_list: ["GET", "/v1/workspaces/{workspace_id}/publications", ["limit","cursor"]],
  publications_preview: ["POST", "/v1/artifacts/{artifact_id}/publication-preview", []],
  publications_publish: ["POST", "/v1/artifacts/{artifact_id}/publication", []],
  publications_republish: ["POST", "/v1/publications/{id}/republish", []],
  publications_withdraw: ["POST", "/v1/publications/{id}/withdraw", []],
  publish_project_update: ["POST", "/v1/projects/{project_id}/updates", []],
  purge_trash_item: ["DELETE", "/v1/workspaces/{workspace_id}/trash/{trash_id}", []],
  put_branding: ["PUT", "/v1/system/instance", []],
  put_mail: ["PUT", "/v1/system/mail", []],
  query_artifacts: ["POST", "/v1/workspaces/{workspace_id}/artifacts/query", ["limit","offset","cursor"]],
  reactivate_user: ["POST", "/v1/system/users/{user_id}/reactivate", []],
  read_passages: ["GET", "/v1/artifacts/{artifact_id}/passages", ["around"]],
  read_search: ["GET", "/v1/workspaces/{workspace_id}/search/reading", ["q"]],
  readiness: ["GET", "/health/ready", []],
  receive_connector_webhook: ["POST", "/v1/webhooks/connectors/{source_id}", []],
  receive_repository_webhook: ["POST", "/v1/webhooks/repositories/{source_id}", []],
  refresh_session: ["POST", "/v1/auth/refresh", []],
  release_connector: ["POST", "/v1/connectors/{source_id}/release", []],
  remove_organization_member: ["DELETE", "/v1/organizations/{organization_id}/members/{user_id}", []],
  remove_own_ai_key: ["DELETE", "/v1/profile/ai-keys/{connection_id}", []],
  remove_project_reference: ["DELETE", "/v1/projects/{project_id}/references/{reference_id}", []],
  remove_task_dependency: ["DELETE", "/v1/task-dependencies/{dependency_id}", []],
  remove_task_reference: ["DELETE", "/v1/tasks/{task_id}/references/{reference_id}", []],
  remove_typed_link: ["DELETE", "/v1/workspaces/{workspace_id}/typed-links", ["from_kind","from_id","to_kind","to_id","relation"]],
  remove_workspace_member: ["DELETE", "/v1/workspaces/{workspace_id}/members/{user_id}", []],
  rendered_preview_pdf: ["GET", "/v1/artifacts/{artifact_id}/rendered-preview", []],
  rendered_preview_status: ["GET", "/v1/artifacts/{artifact_id}/rendered-preview/status", []],
  reopen_milestone: ["POST", "/v1/milestones/{milestone_id}/reopen", []],
  request_artifact_review: ["POST", "/v1/artifacts/{artifact_id}/review-requests", []],
  resend_connector_webhook_delivery: ["POST", "/v1/connectors/{source_id}/webhook/deliveries/{delivery_id}/resend", []],
  resend_repository_webhook_delivery: ["POST", "/v1/repositories/{source_id}/webhook/deliveries/{delivery_id}/resend", []],
  reset_setting: ["DELETE", "/v1/system/settings/{key}", []],
  resolve_search_feedback: ["POST", "/v1/workspaces/{workspace_id}/search-feedback/{feedback_id}/resolve", []],
  restore_artifact_version: ["POST", "/v1/artifacts/{artifact_id}/versions/{version}/restore", []],
  restore_project: ["POST", "/v1/projects/{project_id}/restore", []],
  restore_revision: ["POST", "/v1/memory-cards/{card_id}/revisions/{revision}/restore", []],
  restore_trash_item: ["POST", "/v1/workspaces/{workspace_id}/trash/{trash_id}/restore", []],
  resume_recurring_task: ["POST", "/v1/recurring-tasks/{recurring_id}/resume", []],
  retract_project_update: ["POST", "/v1/project-updates/{update_id}/retract", []],
  retry_job: ["POST", "/v1/system/jobs/{job_id}/retry", []],
  review_ownership_assign: ["PUT", "/v1/workspaces/{workspace_id}/review-assignment", []],
  review_ownership_complete: ["POST", "/v1/workspaces/{workspace_id}/review-assignment/complete", []],
  review_queue: ["GET", "/v1/workspaces/{workspace_id}/review", []],
  revoke_invitation: ["DELETE", "/v1/invitations/{invitation_id}", []],
  revoke_token: ["DELETE", "/v1/profile/tokens/{token_id}", []],
  rotate_secret: ["POST", "/v1/outbound-endpoints/{endpoint_id}/secret", []],
  run_maintenance: ["POST", "/v1/system/maintenance/run", []],
  run_search_checks: ["POST", "/v1/workspaces/{workspace_id}/search-checks/run", []],
  save_organization_template: ["PUT", "/v1/organizations/{organization_id}/templates", []],
  save_own_ai_key: ["PUT", "/v1/profile/ai-keys/{connection_id}", []],
  search_all_workspaces: ["POST", "/v1/search", []],
  search_counts: ["POST", "/v1/workspaces/{workspace_id}/search/counts", []],
  search_health: ["GET", "/v1/workspaces/{workspace_id}/search/health", []],
  search_history: ["GET", "/v1/workspaces/{workspace_id}/search/history", []],
  search_memory_cards: ["POST", "/v1/workspaces/{workspace_id}/memory-cards/search", []],
  search_obstacles: ["POST", "/v1/workspaces/{workspace_id}/search/obstacles", []],
  search_symbols: ["GET", "/v1/workspaces/{workspace_id}/symbols", ["q"]],
  search_workspace: ["POST", "/v1/workspaces/{workspace_id}/search", []],
  send_digest_now: ["POST", "/v1/chat-destinations/{id}/digest", []],
  set_access_policy: ["PUT", "/v1/workspaces/{workspace_id}/access-policy", []],
  set_app_admin: ["PUT", "/v1/system/users/{user_id}/app-admin", []],
  set_artifact_decision: ["PUT", "/v1/artifacts/{artifact_id}/decision", []],
  set_artifact_kind: ["PUT", "/v1/artifacts/{artifact_id}/kind", []],
  set_artifact_labels: ["PUT", "/v1/artifacts/{artifact_id}/labels", []],
  set_connector_token: ["PUT", "/v1/connectors/{source_id}/token", []],
  set_digest_settings: ["PUT", "/v1/workspaces/{workspace_id}/digests", []],
  set_guest_expiry: ["PUT", "/v1/workspaces/{workspace_id}/guests/{user_id}/expiry", []],
  set_notification_preference: ["PUT", "/v1/profile/notification-preferences", []],
  set_onboarding_dismissed: ["PUT", "/v1/workspaces/{workspace_id}/onboarding", []],
  set_policy: ["PUT", "/v1/workspaces/{workspace_id}/approval-policy", []],
  set_read_only: ["PUT", "/v1/system/read-only", []],
  set_repository_deploy_key: ["PUT", "/v1/repositories/{source_id}/deploy-key", []],
  set_repository_token: ["PUT", "/v1/repositories/{source_id}/token", []],
  set_saved_search_sharing: ["PUT", "/v1/saved-searches/{search_id}/sharing", []],
  set_search_alert: ["PUT", "/v1/saved-searches/{search_id}/alert", []],
  set_system_admin: ["PUT", "/v1/system/users/{user_id}/system-admin", []],
  set_task_labels: ["PUT", "/v1/tasks/{task_id}/labels", []],
  set_task_view_sharing: ["PUT", "/v1/task-views/{view_id}/sharing", []],
  set_task_watch: ["PUT", "/v1/tasks/{task_id}/watch", []],
  set_token_workspaces: ["PUT", "/v1/profile/tokens/{token_id}/workspaces", []],
  set_workspace_archived: ["PUT", "/v1/workspaces/{workspace_id}/archive", []],
  slow_statements: ["GET", "/v1/system/slow-statements", []],
  snooze_review_item: ["PUT", "/v1/workspaces/{workspace_id}/review/snoozes", []],
  stop_embedding: ["PUT", "/v1/workspaces/{workspace_id}/embedding", []],
  stop_recurring_task: ["POST", "/v1/recurring-tasks/{recurring_id}/stop", []],
  submit_search_feedback: ["POST", "/v1/workspaces/{workspace_id}/search-feedback", []],
  suggest_glossary_terms: ["POST", "/v1/workspaces/{workspace_id}/glossary/suggest", []],
  suggest_mentions: ["GET", "/v1/workspaces/{workspace_id}/mention-suggestions", ["q"]],
  suggest_search: ["GET", "/v1/workspaces/{workspace_id}/search/suggestion", ["q"]],
  summarize_repository: ["POST", "/v1/repositories/{source_id}/summary", []],
  support_bundle: ["GET", "/v1/system/support-bundle", []],
  symbol_usages: ["GET", "/v1/workspaces/{workspace_id}/symbols/usages", ["q"]],
  sync_connector: ["POST", "/v1/connectors/{source_id}/sync", []],
  sync_repository: ["POST", "/v1/repositories/{source_id}/sync", []],
  system_get_settings: ["GET", "/v1/system/settings", []],
  system_jobs: ["GET", "/v1/system/jobs", ["status","limit","cursor"]],
  system_logs: ["GET", "/v1/system/logs", ["level","audit","category","workspace","q","after","limit","day"]],
  system_metrics: ["GET", "/v1/system/metrics", []],
  system_overview: ["GET", "/v1/system/overview", []],
  system_update_settings: ["PUT", "/v1/system/settings", []],
  system_usage: ["GET", "/v1/system/usage", ["days"]],
  template_detail: ["GET", "/v1/templates/{template_id}", []],
  test_destination: ["POST", "/v1/chat-destinations/{id}/test", []],
  test_endpoint: ["POST", "/v1/outbound-endpoints/{endpoint_id}/test", []],
  test_mail: ["POST", "/v1/system/mail/test", []],
  toggle_task_checklist_item: ["PUT", "/v1/task-checklist/{item_id}", []],
  token_inventory: ["GET", "/v1/system/tokens", []],
  transfer_organization_ownership: ["POST", "/v1/organizations/{organization_id}/transfer-ownership", []],
  transfer_workspace_ownership: ["POST", "/v1/workspaces/{workspace_id}/transfer-ownership", []],
  unlock_user: ["POST", "/v1/system/users/{user_id}/unlock", []],
  update_artifact: ["PUT", "/v1/artifacts/{artifact_id}", []],
  update_artifact_comment: ["PUT", "/v1/comments/{comment_id}", []],
  update_artifact_lifecycle: ["PUT", "/v1/artifacts/{artifact_id}/lifecycle", []],
  update_collaboration_task: ["PUT", "/v1/tasks/{task_id}", []],
  update_destination: ["PUT", "/v1/chat-destinations/{id}", []],
  update_endpoint: ["PUT", "/v1/outbound-endpoints/{endpoint_id}", []],
  update_index_exclusions: ["PUT", "/v1/workspaces/{workspace_id}/index-exclusions", []],
  update_memory_card: ["PUT", "/v1/memory-cards/{card_id}", []],
  update_milestone: ["PUT", "/v1/milestones/{milestone_id}", []],
  update_organization: ["PUT", "/v1/organizations/{organization_id}", []],
  update_profile: ["PUT", "/v1/profile", []],
  update_project: ["PUT", "/v1/projects/{project_id}", []],
  update_recurring_task: ["PUT", "/v1/recurring-tasks/{recurring_id}", []],
  update_repository: ["PUT", "/v1/repositories/{source_id}", []],
  update_search_language: ["PUT", "/v1/workspaces/{workspace_id}/search-language", []],
  update_task_comment: ["PUT", "/v1/task-comments/{comment_id}", []],
  update_task_label: ["PUT", "/v1/task-labels/{label_id}", []],
  update_task_view: ["PUT", "/v1/task-views/{view_id}", []],
  update_text_recognition: ["PUT", "/v1/workspaces/{workspace_id}/text-recognition", []],
  update_workflow_state: ["PUT", "/v1/workflow-states/{state_id}", []],
  update_workspace: ["PUT", "/v1/workspaces/{workspace_id}", []],
  update_workspace_color: ["PUT", "/v1/workspaces/{workspace_id}/color", []],
  update_workspace_icon: ["PUT", "/v1/workspaces/{workspace_id}/icon", []],
  update_workspace_template: ["PUT", "/v1/workspaces/{workspace_id}/template", []],
  upload_artifact: ["POST", "/v1/workspaces/{workspace_id}/artifacts/upload", []],
  upload_artifact_version: ["POST", "/v1/artifacts/{artifact_id}/versions", []],
  upload_part: ["PUT", "/v1/workspaces/{workspace_id}/uploads/{upload_id}", ["offset"]],
  upload_progress: ["GET", "/v1/workspaces/{workspace_id}/uploads/{upload_id}", []],
  upsert_organization_member: ["PUT", "/v1/organizations/{organization_id}/members", []],
  upsert_workspace_member: ["PUT", "/v1/workspaces/{workspace_id}/members", []],
  verify_audit: ["GET", "/v1/system/audit/verify", []],
  workspace_activity_calendar: ["GET", "/v1/workspaces/{workspace_id}/activity/calendar", []],
  workspace_capabilities: ["GET", "/v1/workspaces/{workspace_id}/capabilities", []],
  workspace_changes: ["GET", "/v1/workspaces/{workspace_id}/changes", ["cursor","limit"]],
  workspace_connections: ["GET", "/v1/workspaces/{workspace_id}/connections", ["kind","id"]],
  workspace_decisions: ["GET", "/v1/workspaces/{workspace_id}/decisions", ["limit","cursor"]],
  workspace_health: ["GET", "/v1/workspaces/{workspace_id}/health", []],
  workspace_knowledge_map: ["GET", "/v1/workspaces/{workspace_id}/knowledge-map", []],
  workspace_metrics: ["GET", "/v1/workspaces/{workspace_id}/metrics", []],
  workspace_overview: ["GET", "/v1/workspaces/{workspace_id}/overview", []],
  workspace_template: ["GET", "/v1/workspaces/{workspace_id}/template", []],
};

/** The lists that answer in pages. */
export type Paged = "list_artifact_chunks" | "list_artifact_comments" | "list_artifacts" | "list_collaboration_tasks" | "list_folders" | "list_glossary" | "list_memory_cards" | "list_organization_members" | "list_projects" | "list_recurring_tasks" | "list_repository_files" | "list_task_comments" | "list_users" | "list_workspace_jobs" | "list_workspace_members" | "publications_list" | "query_artifacts" | "system_jobs" | "workspace_decisions";

/** The server refused the request: `code` is stable, `message` is for a person. */
export class RepoMemoError extends Error {
  constructor(readonly status: number, readonly code: string, message: string) {
    super(message);
    this.name = "RepoMemoError";
  }
}

export class RepoMemo {
  private readonly url: string;

  /** `url` is the server's address; `token` a personal access token (`rmp_…`). */
  constructor(url: string, private readonly token: string) {
    this.url = url.replace(/\/+$/, "");
  }

  /** Calls a route by its name, with its path and query parameters and its `body`. */
  async call<Name extends keyof Operations>(name: Name, input: Operations[Name]["input"]): Promise<Operations[Name]["answer"]> {
    const response = await this.send(name, input);
    if (response.status === 204) return undefined as Operations[Name]["answer"];
    const isJson = response.headers.get("content-type")?.startsWith("application/json");
    return (isJson ? await response.json() : response) as Operations[Name]["answer"];
  }

  /** Every entry of a list that answers in pages, reading the next page when it is needed. */
  async *each<Name extends Paged>(name: Name, input: Operations[Name]["input"]): AsyncGenerator<Operations[Name]["answer"][number]> {
    let cursor: string | null = null;
    do {
      const response = await this.send(name, { limit: 100, ...input, ...(cursor ? { cursor } : {}) });
      yield* (await response.json()) as Operations[Name]["answer"];
      cursor = response.headers.get("x-next-cursor");
    } while (cursor);
  }

  private async send(name: keyof Operations, input: object): Promise<Response> {
    const given = input as Record<string, unknown>;
    const [method, path, query] = ROUTES[name];
    const search = new URLSearchParams();
    for (const parameter of query) if (given[parameter] != null) search.set(parameter, String(given[parameter]));
    const headers = new Headers(given.headers as Record<string, string> | undefined);
    headers.set("authorization", `Bearer ${this.token}`);
    if (typeof given.idempotency_key === "string") headers.set("idempotency-key", given.idempotency_key);
    const raw = given.body instanceof Blob || given.body instanceof Uint8Array;
    if (given.body !== undefined) headers.set("content-type", raw ? "application/octet-stream" : "application/json");
    const address = path.replace(/\{(\w+)\}/g, (_, parameter: string) => encodeURIComponent(String(given[parameter])));
    const response = await fetch(`${this.url}${address}${search.size ? `?${search}` : ""}`, {
      method, headers, body: raw ? (given.body as BodyInit) : given.body === undefined ? undefined : JSON.stringify(given.body),
    });
    if (response.ok) return response;
    const failure = await response.json().catch(() => null) as { error?: { code?: string; message?: string } } | null;
    throw new RepoMemoError(response.status, failure?.error?.code ?? "unknown", failure?.error?.message ?? response.statusText);
  }
}
