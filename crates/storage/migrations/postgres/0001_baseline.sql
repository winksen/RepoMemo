-- PostgreSQL baseline: the SQLite schema after migration 0115 (V0.11.166).
-- Types: INTEGER -> BIGINT (flags stay 0 or 1), REAL -> DOUBLE PRECISION, BLOB -> BYTEA, times and ids and JSON stay TEXT.
-- Left out: the FTS5 tables and their triggers (V0.11.182 and V0.11.183 add the PostgreSQL search columns).
-- users.email is unique without regard to case through an index on lower(email), in place of COLLATE NOCASE.

CREATE TABLE workspaces (
  id TEXT PRIMARY KEY,
  name TEXT NOT NULL,
  created_at TEXT NOT NULL,
  updated_at TEXT NOT NULL,
  settings_json TEXT NOT NULL DEFAULT '{}'
);

CREATE TABLE users (
  id TEXT PRIMARY KEY,
  email TEXT NOT NULL,
  display_name TEXT NOT NULL,
  password_hash TEXT NOT NULL,
  created_at TEXT NOT NULL,
  updated_at TEXT NOT NULL
, last_connected_at TEXT, session_version BIGINT NOT NULL DEFAULT 0, is_system_admin BIGINT NOT NULL DEFAULT 0, is_app_admin BIGINT NOT NULL DEFAULT 0, email_unverified_at TEXT, deactivated_at TEXT, anonymized_at TEXT, is_cairn_admin BIGINT NOT NULL DEFAULT 0 CHECK (is_cairn_admin IN (0,1)));

CREATE TABLE assistant_conversations (
  id TEXT PRIMARY KEY,
  workspace_id TEXT NOT NULL REFERENCES workspaces(id) ON DELETE CASCADE,
  user_id TEXT NOT NULL REFERENCES users(id) ON DELETE CASCADE,
  title TEXT NOT NULL,
  created_at TEXT NOT NULL,
  updated_at TEXT NOT NULL
, summary_json TEXT, decision_offers_off BIGINT NOT NULL DEFAULT 0, all_workspaces BIGINT NOT NULL DEFAULT 0, origin TEXT NOT NULL DEFAULT 'chat' CHECK (origin IN ('chat', 'inbox')), cairn_model_id TEXT);

CREATE TABLE agent_conversation_shares (
  conversation_id TEXT PRIMARY KEY REFERENCES assistant_conversations(id) ON DELETE CASCADE,
  workspace_id TEXT NOT NULL REFERENCES workspaces(id) ON DELETE CASCADE,
  shared_by TEXT NOT NULL REFERENCES users(id) ON DELETE CASCADE,
  shared_at TEXT NOT NULL
);

CREATE TABLE assistant_turns (
  id TEXT PRIMARY KEY,
  conversation_id TEXT NOT NULL REFERENCES assistant_conversations(id) ON DELETE CASCADE,
  position BIGINT NOT NULL,
  label TEXT NOT NULL,
  request_json TEXT NOT NULL,
  reply_json TEXT NOT NULL,
  created_at TEXT NOT NULL
);

CREATE TABLE agent_corrections (
  id TEXT PRIMARY KEY,
  workspace_id TEXT NOT NULL REFERENCES workspaces(id) ON DELETE CASCADE,
  user_id TEXT NOT NULL REFERENCES users(id) ON DELETE CASCADE,
  conversation_id TEXT REFERENCES assistant_conversations(id) ON DELETE CASCADE,
  turn_id TEXT REFERENCES assistant_turns(id) ON DELETE SET NULL,
  text TEXT NOT NULL,
  state TEXT NOT NULL DEFAULT 'open' CHECK (state IN ('open', 'reviewed', 'dismissed')),
  created_at TEXT NOT NULL
);

CREATE TABLE agent_personal_memory (
  id TEXT PRIMARY KEY,
  user_id TEXT NOT NULL REFERENCES users(id) ON DELETE CASCADE,
  workspace_id TEXT REFERENCES workspaces(id) ON DELETE CASCADE,
  text TEXT NOT NULL,
  source_turn_id TEXT REFERENCES assistant_turns(id) ON DELETE SET NULL,
  created_at TEXT NOT NULL,
  updated_at TEXT NOT NULL
);

CREATE TABLE agent_personal_memory_settings (
  user_id TEXT PRIMARY KEY REFERENCES users(id) ON DELETE CASCADE,
  enabled BIGINT NOT NULL DEFAULT 1
);

CREATE TABLE folders (
  id TEXT PRIMARY KEY,
  workspace_id TEXT NOT NULL,
  parent_id TEXT,
  name TEXT NOT NULL,
  created_by TEXT,
  created_at TEXT NOT NULL
);

CREATE TABLE agent_routines (
  id TEXT PRIMARY KEY,
  workspace_id TEXT NOT NULL REFERENCES workspaces(id) ON DELETE CASCADE,
  owner_id TEXT NOT NULL REFERENCES users(id) ON DELETE CASCADE,
  title TEXT NOT NULL,
  prompt TEXT NOT NULL,
  -- A RecurringSchedule as JSON: daily, weekly or monthly, as for recurring tasks.
  schedule_json TEXT NOT NULL,
  -- The date (YYYY-MM-DD, UTC) of the next run; the run happens in the first maintenance pass on or after it.
  next_run_date TEXT NOT NULL,
  state TEXT NOT NULL DEFAULT 'active' CHECK (state IN ('active', 'paused')),
  pause_reason TEXT,
  failures BIGINT NOT NULL DEFAULT 0,
  last_run_at TEXT,
  conversation_id TEXT REFERENCES assistant_conversations(id) ON DELETE SET NULL,
  created_at TEXT NOT NULL
, event_kind TEXT CHECK (event_kind IN ('files_indexed', 'file_outdated')), event_folder_id TEXT REFERENCES folders(id) ON DELETE SET NULL, event_checked_at TEXT, event_runs_day TEXT, event_runs BIGINT NOT NULL DEFAULT 0, event_capped_day TEXT);

CREATE TABLE agent_runs (
  id TEXT PRIMARY KEY,
  turn_id TEXT REFERENCES assistant_turns(id) ON DELETE CASCADE,
  conversation_id TEXT NOT NULL REFERENCES assistant_conversations(id) ON DELETE CASCADE,
  user_id TEXT NOT NULL REFERENCES users(id) ON DELETE CASCADE,
  workspace_id TEXT NOT NULL REFERENCES workspaces(id) ON DELETE CASCADE,
  origin TEXT NOT NULL CHECK (origin IN ('chat', 'routine', 'inbox')),
  provider_id TEXT,
  model TEXT,
  tool_mode TEXT,
  state TEXT NOT NULL CHECK (state IN ('running', 'answered', 'awaiting_confirmation', 'partial', 'failed', 'cancelled')),
  steps BIGINT NOT NULL DEFAULT 0,
  input_tokens BIGINT NOT NULL DEFAULT 0,
  output_tokens BIGINT NOT NULL DEFAULT 0,
  started_at TEXT NOT NULL,
  ended_at TEXT
);

CREATE TABLE agent_steps (
  run_id TEXT NOT NULL REFERENCES agent_runs(id) ON DELETE CASCADE,
  position BIGINT NOT NULL,
  kind TEXT NOT NULL CHECK (kind IN ('model', 'tool', 'proposal', 'answer', 'note')),
  tool TEXT,
  arguments_json TEXT,
  summary TEXT NOT NULL,
  evidence_json TEXT NOT NULL DEFAULT '[]',
  duration_ms BIGINT NOT NULL DEFAULT 0,
  error TEXT,
  PRIMARY KEY (run_id, position)
);

CREATE TABLE agent_upkeep_findings (
  id TEXT PRIMARY KEY,
  workspace_id TEXT NOT NULL REFERENCES workspaces(id) ON DELETE CASCADE,
  -- possible_contradiction, unanswered_question or unused_playbook
  kind TEXT NOT NULL,
  -- Stable for the same facts, so a finding that was resolved is not raised again.
  fingerprint TEXT NOT NULL,
  title TEXT NOT NULL,
  detail TEXT NOT NULL,
  evidence TEXT NOT NULL DEFAULT '',
  artifact_id TEXT,
  state TEXT NOT NULL DEFAULT 'open' CHECK (state IN ('open', 'resolved')),
  created_at TEXT NOT NULL,
  UNIQUE (workspace_id, fingerprint)
);

CREATE TABLE agent_upkeep_settings (
  workspace_id TEXT PRIMARY KEY REFERENCES workspaces(id) ON DELETE CASCADE,
  enabled BIGINT NOT NULL DEFAULT 0,
  last_run_at TEXT
);

CREATE TABLE ai_usage_daily (
  workspace_id TEXT NOT NULL REFERENCES workspaces(id) ON DELETE CASCADE,
  day TEXT NOT NULL,
  kind TEXT NOT NULL,
  calls BIGINT NOT NULL DEFAULT 0,
  refused BIGINT NOT NULL DEFAULT 0, tokens BIGINT NOT NULL DEFAULT 0,
  PRIMARY KEY (workspace_id, day, kind)
);

CREATE TABLE sources (
  id TEXT PRIMARY KEY,
  workspace_id TEXT NOT NULL REFERENCES workspaces(id) ON DELETE CASCADE,
  type TEXT NOT NULL,
  name TEXT NOT NULL,
  root_uri TEXT,
  last_indexed_at TEXT,
  status TEXT NOT NULL DEFAULT 'pending',
  metadata_json TEXT NOT NULL DEFAULT '{}',
  created_at TEXT NOT NULL,
  updated_at TEXT NOT NULL
);

CREATE TABLE blobs (
  hash TEXT PRIMARY KEY,
  storage_uri TEXT NOT NULL,
  size_bytes BIGINT NOT NULL,
  mime_type TEXT,
  created_at TEXT NOT NULL
);

CREATE TABLE artifacts (
  id TEXT PRIMARY KEY,
  workspace_id TEXT NOT NULL REFERENCES workspaces(id) ON DELETE CASCADE,
  source_id TEXT NOT NULL REFERENCES sources(id) ON DELETE CASCADE,
  type TEXT NOT NULL,
  title TEXT NOT NULL,
  path TEXT NOT NULL,
  content_hash TEXT NOT NULL REFERENCES blobs(hash),
  mime_type TEXT,
  language TEXT,
  size_bytes BIGINT NOT NULL,
  created_at TEXT NOT NULL,
  updated_at TEXT NOT NULL,
  indexed_at TEXT,
  metadata_json TEXT NOT NULL DEFAULT '{}', index_version BIGINT NOT NULL DEFAULT 0, folder_id TEXT,
  UNIQUE(workspace_id, source_id, path, content_hash)
);

CREATE TABLE artifact_comments (
  id TEXT PRIMARY KEY,
  workspace_id TEXT NOT NULL REFERENCES workspaces(id) ON DELETE CASCADE,
  artifact_id TEXT NOT NULL REFERENCES artifacts(id) ON DELETE CASCADE,
  author_user_id TEXT NOT NULL REFERENCES users(id) ON DELETE CASCADE,
  body TEXT NOT NULL,
  created_at TEXT NOT NULL,
  updated_at TEXT NOT NULL
);

CREATE TABLE artifact_index_failures (
  artifact_id TEXT PRIMARY KEY,
  message TEXT NOT NULL,
  attempts BIGINT NOT NULL,
  failed_at TEXT NOT NULL
);

CREATE TABLE artifact_lifecycle (
  artifact_id TEXT PRIMARY KEY REFERENCES artifacts(id) ON DELETE CASCADE,
  workspace_id TEXT NOT NULL REFERENCES workspaces(id) ON DELETE CASCADE,
  status TEXT NOT NULL DEFAULT 'active',
  owner_user_id TEXT REFERENCES users(id) ON DELETE SET NULL,
  review_note TEXT NOT NULL DEFAULT '',
  reviewed_by_user_id TEXT REFERENCES users(id) ON DELETE SET NULL,
  reviewed_at TEXT,
  superseded_by_artifact_id TEXT REFERENCES artifacts(id) ON DELETE SET NULL,
  created_at TEXT NOT NULL,
  updated_at TEXT NOT NULL
);

CREATE TABLE artifact_lifecycle_events (
  id TEXT PRIMARY KEY,
  artifact_id TEXT NOT NULL REFERENCES artifacts(id) ON DELETE CASCADE,
  actor_user_id TEXT REFERENCES users(id) ON DELETE SET NULL,
  action TEXT NOT NULL,
  detail TEXT NOT NULL,
  created_at TEXT NOT NULL
);

CREATE TABLE artifact_mentions (
  workspace_id TEXT NOT NULL REFERENCES workspaces(id) ON DELETE CASCADE,
  from_artifact_id TEXT NOT NULL REFERENCES artifacts(id) ON DELETE CASCADE,
  to_artifact_id TEXT NOT NULL REFERENCES artifacts(id) ON DELETE CASCADE,
  -- file, symbol or commit
  kind TEXT NOT NULL,
  -- the path, symbol name or commit id as the text named it
  label TEXT NOT NULL,
  PRIMARY KEY (from_artifact_id, to_artifact_id, kind, label)
);

CREATE TABLE artifact_versions (
  id TEXT PRIMARY KEY,
  artifact_id TEXT NOT NULL REFERENCES artifacts(id) ON DELETE CASCADE,
  workspace_id TEXT NOT NULL REFERENCES workspaces(id) ON DELETE CASCADE,
  version BIGINT NOT NULL,
  content_hash TEXT NOT NULL,
  size_bytes BIGINT NOT NULL,
  mime_type TEXT,
  -- when this content became the file's current content
  became_current_at TEXT NOT NULL,
  -- when it was replaced, and by whom (the person who uploaded the next version)
  replaced_at TEXT NOT NULL,
  replaced_by_user_id TEXT REFERENCES users(id) ON DELETE SET NULL,
  UNIQUE (artifact_id, version)
);

CREATE TABLE organizations (
  id TEXT PRIMARY KEY,
  name TEXT NOT NULL,
  created_at TEXT NOT NULL,
  updated_at TEXT NOT NULL
, description TEXT, icon TEXT);

CREATE TABLE cairn_abilities (
  id TEXT PRIMARY KEY,
  scope TEXT NOT NULL CHECK (scope IN ('organization', 'workspace')),
  organization_id TEXT REFERENCES organizations(id) ON DELETE CASCADE,
  workspace_id TEXT REFERENCES workspaces(id) ON DELETE CASCADE,
  name TEXT NOT NULL,
  command TEXT NOT NULL,
  description TEXT NOT NULL DEFAULT '',
  enabled BIGINT NOT NULL DEFAULT 1 CHECK (enabled IN (0, 1)),
  current_version BIGINT NOT NULL DEFAULT 1,
  created_at TEXT NOT NULL,
  updated_at TEXT NOT NULL,
  created_by TEXT REFERENCES users(id) ON DELETE SET NULL, source_playbook_id TEXT,
  CHECK ((scope = 'organization' AND organization_id IS NOT NULL AND workspace_id IS NULL)
      OR (scope = 'workspace' AND workspace_id IS NOT NULL AND organization_id IS NULL))
);

CREATE TABLE cairn_ability_versions (
  ability_id TEXT NOT NULL REFERENCES cairn_abilities(id) ON DELETE CASCADE,
  version BIGINT NOT NULL,
  instructions TEXT NOT NULL,
  tools_json TEXT NOT NULL DEFAULT '[]',
  inputs_json TEXT NOT NULL DEFAULT '[]',
  output_template TEXT NOT NULL DEFAULT '',
  created_at TEXT NOT NULL,
  created_by TEXT REFERENCES users(id) ON DELETE SET NULL,
  PRIMARY KEY (ability_id, version)
);

CREATE TABLE cairn_briefs (
  id TEXT PRIMARY KEY,
  workspace_id TEXT NOT NULL REFERENCES workspaces(id) ON DELETE CASCADE,
  version BIGINT NOT NULL,
  state TEXT NOT NULL CHECK (state IN ('preparing', 'ready', 'failed', 'approved', 'rejected', 'superseded')),
  model TEXT,
  error TEXT,
  job_id TEXT,
  created_at TEXT NOT NULL,
  finished_at TEXT,
  approved_by TEXT REFERENCES users(id) ON DELETE SET NULL,
  approved_at TEXT,
  UNIQUE (workspace_id, version)
);

CREATE TABLE cairn_brief_sections (
  brief_id TEXT NOT NULL REFERENCES cairn_briefs(id) ON DELETE CASCADE,
  key TEXT NOT NULL,
  position BIGINT NOT NULL,
  title TEXT NOT NULL,
  body TEXT NOT NULL,
  sources_json TEXT NOT NULL DEFAULT '[]',
  edited BIGINT NOT NULL DEFAULT 0,
  PRIMARY KEY (brief_id, key)
);

CREATE TABLE cairn_budget_notices (
  organization_id TEXT NOT NULL REFERENCES organizations(id) ON DELETE CASCADE,
  month TEXT NOT NULL,
  threshold BIGINT NOT NULL CHECK (threshold IN (80, 100)),
  notified_at TEXT NOT NULL,
  PRIMARY KEY (organization_id, month, threshold)
);

CREATE TABLE cairn_connections (
  id TEXT PRIMARY KEY,
  kind TEXT NOT NULL CHECK (kind IN ('ollama', 'openrouter', 'openai_compatible')),
  name TEXT NOT NULL,
  base_url TEXT NOT NULL,
  api_key_sealed TEXT,
  locality TEXT NOT NULL CHECK (locality IN ('local', 'cloud')),
  enabled BIGINT NOT NULL DEFAULT 1 CHECK (enabled IN (0, 1)),
  cloud_acknowledged_at TEXT,
  cloud_acknowledged_by TEXT REFERENCES users(id) ON DELETE SET NULL,
  version BIGINT NOT NULL DEFAULT 1,
  created_at TEXT NOT NULL,
  updated_at TEXT NOT NULL,
  updated_by TEXT REFERENCES users(id) ON DELETE SET NULL
);

CREATE TABLE cairn_models (
  id TEXT PRIMARY KEY,
  connection_id TEXT NOT NULL REFERENCES cairn_connections(id) ON DELETE RESTRICT,
  model_id TEXT NOT NULL,
  display_name TEXT NOT NULL,
  purpose TEXT NOT NULL CHECK (purpose IN ('text', 'vision', 'embedding')),
  tool_mode TEXT NOT NULL DEFAULT 'none' CHECK (tool_mode IN ('none', 'json', 'native')),
  context_tokens BIGINT NOT NULL DEFAULT 0,
  vision BIGINT NOT NULL DEFAULT 0 CHECK (vision IN (0, 1)),
  evaluation_json TEXT,
  fallback_model_id TEXT REFERENCES cairn_models(id) ON DELETE SET NULL,
  roles_json TEXT,
  enabled BIGINT NOT NULL DEFAULT 1 CHECK (enabled IN (0, 1)),
  version BIGINT NOT NULL DEFAULT 1,
  created_at TEXT NOT NULL,
  updated_at TEXT NOT NULL,
  updated_by TEXT REFERENCES users(id) ON DELETE SET NULL,
  UNIQUE (connection_id, model_id, purpose)
);

CREATE TABLE chat_destinations (
  id TEXT PRIMARY KEY,
  workspace_id TEXT NOT NULL REFERENCES workspaces(id) ON DELETE CASCADE,
  provider TEXT NOT NULL CHECK (provider IN ('slack')),
  name TEXT NOT NULL,
  host TEXT NOT NULL,
  sealed_url TEXT NOT NULL,
  digests_json TEXT NOT NULL,
  enabled BIGINT NOT NULL DEFAULT 1,
  created_by_user_id TEXT REFERENCES users(id) ON DELETE SET NULL,
  created_at TEXT NOT NULL,
  updated_at TEXT NOT NULL,
  last_sent_at TEXT,
  last_error TEXT
);

CREATE TABLE chat_digest_log (
  destination_id TEXT NOT NULL REFERENCES chat_destinations(id) ON DELETE CASCADE,
  digest_kind TEXT NOT NULL,
  window_key TEXT NOT NULL,
  claimed_at TEXT NOT NULL,
  PRIMARY KEY (destination_id, digest_kind, window_key)
);

CREATE TABLE chunks (
  id TEXT PRIMARY KEY,
  artifact_id TEXT NOT NULL REFERENCES artifacts(id) ON DELETE CASCADE,
  workspace_id TEXT NOT NULL REFERENCES workspaces(id) ON DELETE CASCADE,
  chunk_index BIGINT NOT NULL,
  text TEXT NOT NULL,
  token_count BIGINT,
  start_line BIGINT,
  end_line BIGINT,
  heading_path TEXT,
  content_hash TEXT NOT NULL,
  embedding_status TEXT NOT NULL DEFAULT 'not_configured',
  metadata_json TEXT NOT NULL DEFAULT '{}',
  UNIQUE(artifact_id, chunk_index)
);

CREATE TABLE chunk_embeddings (
  chunk_id TEXT PRIMARY KEY REFERENCES chunks(id) ON DELETE CASCADE,
  workspace_id TEXT NOT NULL REFERENCES workspaces(id) ON DELETE CASCADE,
  model TEXT NOT NULL,
  dimensions BIGINT NOT NULL,
  vector_blob BYTEA NOT NULL,
  created_at TEXT NOT NULL,
  updated_at TEXT NOT NULL
);

CREATE TABLE connector_items (
  source_id TEXT NOT NULL REFERENCES sources(id) ON DELETE CASCADE,
  external_id TEXT NOT NULL,
  artifact_id TEXT NOT NULL REFERENCES artifacts(id) ON DELETE CASCADE,
  kind TEXT NOT NULL,
  state TEXT NOT NULL,
  content_hash TEXT NOT NULL,
  remote_updated_at TEXT NOT NULL,
  updated_at TEXT NOT NULL,
  PRIMARY KEY (source_id, external_id)
);

CREATE TABLE connector_quarantine (
  source_id TEXT PRIMARY KEY REFERENCES sources(id) ON DELETE CASCADE,
  workspace_id TEXT NOT NULL REFERENCES workspaces(id) ON DELETE CASCADE,
  reason TEXT NOT NULL CHECK (reason IN ('access_revoked', 'access_denied', 'not_found')),
  detail TEXT NOT NULL,
  items BIGINT NOT NULL DEFAULT 0,
  quarantined_at TEXT NOT NULL
);

CREATE TABLE directory_imports (
  workspace_id TEXT NOT NULL REFERENCES workspaces(id) ON DELETE CASCADE,
  source_key TEXT NOT NULL,
  path TEXT NOT NULL,
  artifact_id TEXT NOT NULL REFERENCES artifacts(id) ON DELETE CASCADE,
  source_hash TEXT NOT NULL,
  updated_at TEXT NOT NULL,
  PRIMARY KEY (workspace_id, source_key, path)
);

CREATE TABLE email_verifications (
  token_hash TEXT PRIMARY KEY,
  user_id TEXT NOT NULL REFERENCES users(id) ON DELETE CASCADE,
  email TEXT NOT NULL,
  created_at TEXT NOT NULL,
  expires_at TEXT NOT NULL,
  used_at TEXT
);

CREATE TABLE identity_flows (
    state_hash TEXT PRIMARY KEY,
    proof_hash TEXT NOT NULL,
    payload TEXT NOT NULL,
    phase TEXT NOT NULL CHECK (phase IN ('pending','exchanging','done','failed')),
    expires_at BIGINT NOT NULL
);

CREATE TABLE identity_group_grants (
    user_id TEXT NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    scope TEXT NOT NULL CHECK (scope IN ('organization','workspace')),
    target_id TEXT NOT NULL,
    role TEXT NOT NULL,
    group_name TEXT NOT NULL,
    created_at TEXT NOT NULL,
    PRIMARY KEY (user_id, scope, target_id)
);

CREATE TABLE identity_logout_tokens (
    jti_hash TEXT PRIMARY KEY,
    expires_at BIGINT NOT NULL
);

CREATE TABLE identity_provider (
    id BIGINT PRIMARY KEY CHECK (id = 1),
    configuration TEXT NOT NULL,
    client_secret TEXT NOT NULL,
    updated_at TEXT NOT NULL
);

CREATE TABLE indexing_jobs (
  id TEXT PRIMARY KEY,
  workspace_id TEXT NOT NULL REFERENCES workspaces(id) ON DELETE CASCADE,
  source_id TEXT REFERENCES sources(id) ON DELETE CASCADE,
  status TEXT NOT NULL,
  stage TEXT NOT NULL,
  progress_current BIGINT NOT NULL DEFAULT 0,
  progress_total BIGINT,
  error_message TEXT,
  created_at TEXT NOT NULL,
  updated_at TEXT NOT NULL
, kind TEXT NOT NULL DEFAULT 'indexing', cancel_requested BIGINT NOT NULL DEFAULT 0, started_by TEXT);

CREATE TABLE invitations (
  id TEXT PRIMARY KEY,
  token_hash TEXT NOT NULL UNIQUE,
  email TEXT NOT NULL,
  target_type TEXT NOT NULL CHECK (target_type IN ('organization', 'workspace')),
  target_id TEXT NOT NULL,
  role TEXT NOT NULL,
  invited_by_user_id TEXT REFERENCES users(id) ON DELETE SET NULL,
  created_at TEXT NOT NULL,
  expires_at TEXT NOT NULL,
  accepted_at TEXT,
  accepted_by_user_id TEXT REFERENCES users(id) ON DELETE SET NULL,
  revoked_at TEXT
);

CREATE TABLE linked_identities (
    issuer TEXT NOT NULL,
    subject TEXT NOT NULL,
    user_id TEXT NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    created_at TEXT NOT NULL, confirmed BIGINT NOT NULL DEFAULT 1 CHECK (confirmed IN (0,1)),
    PRIMARY KEY (issuer, subject),
    UNIQUE (issuer, user_id)
);

CREATE TABLE links (
  id TEXT PRIMARY KEY,
  workspace_id TEXT NOT NULL REFERENCES workspaces(id) ON DELETE CASCADE,
  from_id TEXT NOT NULL,
  from_type TEXT NOT NULL,
  to_id TEXT NOT NULL,
  to_type TEXT NOT NULL,
  relation_type TEXT NOT NULL,
  confidence DOUBLE PRECISION,
  created_by TEXT NOT NULL,
  metadata_json TEXT NOT NULL DEFAULT '{}',
  created_at TEXT NOT NULL
);

CREATE TABLE mail_digests (
  user_id TEXT PRIMARY KEY REFERENCES users(id) ON DELETE CASCADE,
  last_sent_at TEXT NOT NULL
);

CREATE TABLE mail_outbox (
  id TEXT PRIMARY KEY,
  to_address TEXT NOT NULL,
  subject TEXT NOT NULL,
  body TEXT NOT NULL,
  kind TEXT NOT NULL,
  status TEXT NOT NULL CHECK (status IN ('queued', 'sending', 'sent', 'failed')),
  attempts BIGINT NOT NULL DEFAULT 0,
  last_error TEXT,
  created_at TEXT NOT NULL,
  next_attempt_at TEXT,
  sent_at TEXT
);

CREATE TABLE mail_settings (
  id BIGINT PRIMARY KEY CHECK (id = 1),
  enabled BIGINT NOT NULL DEFAULT 0,
  host TEXT NOT NULL DEFAULT '',
  port BIGINT NOT NULL DEFAULT 587,
  security TEXT NOT NULL DEFAULT 'starttls' CHECK (security IN ('tls', 'starttls')),
  username TEXT NOT NULL DEFAULT '',
  password_sealed TEXT,
  from_address TEXT NOT NULL DEFAULT '',
  from_name TEXT NOT NULL DEFAULT '',
  updated_at TEXT NOT NULL,
  updated_by_user_id TEXT REFERENCES users(id) ON DELETE SET NULL
);

CREATE TABLE memory_cards (
  id TEXT PRIMARY KEY,
  workspace_id TEXT NOT NULL REFERENCES workspaces(id) ON DELETE CASCADE,
  title TEXT NOT NULL,
  body_markdown TEXT NOT NULL,
  source TEXT NOT NULL,
  confidence DOUBLE PRECISION,
  created_at TEXT NOT NULL,
  updated_at TEXT NOT NULL,
  metadata_json TEXT NOT NULL DEFAULT '{}'
);

CREATE TABLE memory_card_approvals (
  id BIGINT GENERATED BY DEFAULT AS IDENTITY PRIMARY KEY,
  card_id TEXT NOT NULL REFERENCES memory_cards(id) ON DELETE CASCADE,
  workspace_id TEXT NOT NULL REFERENCES workspaces(id) ON DELETE CASCADE,
  revision BIGINT NOT NULL,
  decision TEXT NOT NULL CHECK (decision IN ('approved', 'withdrawn')),
  user_id TEXT REFERENCES users(id) ON DELETE SET NULL,
  note TEXT NOT NULL DEFAULT '',
  created_at TEXT NOT NULL
);

CREATE TABLE memory_card_imported_approvals (
  id BIGINT GENERATED BY DEFAULT AS IDENTITY PRIMARY KEY,
  card_id TEXT NOT NULL REFERENCES memory_cards(id) ON DELETE CASCADE,
  workspace_id TEXT NOT NULL REFERENCES workspaces(id) ON DELETE CASCADE,
  revision BIGINT NOT NULL,
  decision TEXT NOT NULL,
  person_label TEXT NOT NULL,
  note TEXT NOT NULL DEFAULT '',
  decided_at TEXT NOT NULL,
  imported_at TEXT NOT NULL
);

CREATE TABLE memory_card_revisions (
  id TEXT PRIMARY KEY,
  card_id TEXT NOT NULL REFERENCES memory_cards(id) ON DELETE CASCADE,
  workspace_id TEXT NOT NULL REFERENCES workspaces(id) ON DELETE CASCADE,
  revision BIGINT NOT NULL,
  title TEXT NOT NULL,
  body_markdown TEXT NOT NULL,
  source TEXT NOT NULL,
  confidence DOUBLE PRECISION,
  citations_json TEXT NOT NULL DEFAULT '[]',
  created_by_user_id TEXT REFERENCES users(id) ON DELETE SET NULL,
  created_at TEXT NOT NULL,
  -- the revision number this one restored, when it was made by a restore
  restored_from BIGINT, author_label TEXT, import_baseline BIGINT NOT NULL DEFAULT 0,
  UNIQUE (card_id, revision)
);

CREATE TABLE notification_preferences (
  user_id TEXT NOT NULL REFERENCES users(id) ON DELETE CASCADE,
  kind TEXT NOT NULL,
  channel TEXT NOT NULL CHECK (channel IN ('both', 'app', 'mail', 'none')),
  updated_at TEXT NOT NULL,
  PRIMARY KEY (user_id, kind)
);

CREATE TABLE onboarding_dismissals (
  user_id TEXT NOT NULL REFERENCES users(id) ON DELETE CASCADE,
  workspace_id TEXT NOT NULL REFERENCES workspaces(id) ON DELETE CASCADE,
  dismissed_at TEXT NOT NULL,
  PRIMARY KEY (user_id, workspace_id)
);

CREATE TABLE organization_cairn_settings (
  organization_id TEXT PRIMARY KEY REFERENCES organizations(id) ON DELETE CASCADE,
  policy_json TEXT NOT NULL DEFAULT '{}',
  version BIGINT NOT NULL DEFAULT 1,
  updated_at TEXT NOT NULL,
  updated_by TEXT REFERENCES users(id) ON DELETE SET NULL
);

CREATE TABLE organization_memberships (
  organization_id TEXT NOT NULL REFERENCES organizations(id) ON DELETE CASCADE,
  user_id TEXT NOT NULL REFERENCES users(id) ON DELETE CASCADE,
  role TEXT NOT NULL CHECK(role IN ('owner', 'admin', 'member')),
  created_at TEXT NOT NULL,
  PRIMARY KEY (organization_id, user_id)
);

CREATE TABLE organization_templates (
  id TEXT PRIMARY KEY,
  organization_id TEXT NOT NULL REFERENCES organizations(id) ON DELETE CASCADE,
  template_id TEXT NOT NULL,
  version BIGINT NOT NULL,
  name TEXT NOT NULL,
  summary TEXT NOT NULL,
  definition_json TEXT NOT NULL,
  note TEXT NOT NULL DEFAULT '',
  created_by_user_id TEXT REFERENCES users(id) ON DELETE SET NULL,
  created_at TEXT NOT NULL,
  UNIQUE (organization_id, template_id, version)
);

CREATE TABLE outbound_endpoints (
  id TEXT PRIMARY KEY,
  workspace_id TEXT NOT NULL REFERENCES workspaces(id) ON DELETE CASCADE,
  name TEXT NOT NULL,
  url TEXT NOT NULL,
  sealed_secret TEXT NOT NULL,
  events_json TEXT NOT NULL,
  enabled BIGINT NOT NULL DEFAULT 1,
  created_by_user_id TEXT REFERENCES users(id) ON DELETE SET NULL,
  created_at TEXT NOT NULL,
  updated_at TEXT NOT NULL,
  last_delivered_at TEXT
);

CREATE TABLE outbound_deliveries (
  id TEXT PRIMARY KEY,
  endpoint_id TEXT NOT NULL REFERENCES outbound_endpoints(id) ON DELETE CASCADE,
  workspace_id TEXT NOT NULL REFERENCES workspaces(id) ON DELETE CASCADE,
  event_id TEXT NOT NULL,
  event_type TEXT NOT NULL,
  payload_json TEXT NOT NULL,
  status TEXT NOT NULL CHECK (status IN ('pending', 'delivered', 'failed', 'cancelled')),
  attempts BIGINT NOT NULL DEFAULT 0,
  next_attempt_at TEXT,
  last_status_code BIGINT,
  last_error TEXT,
  created_at TEXT NOT NULL,
  delivered_at TEXT,
  UNIQUE (endpoint_id, event_id)
);

CREATE TABLE password_resets (
  token_hash TEXT PRIMARY KEY,
  user_id TEXT NOT NULL REFERENCES users(id) ON DELETE CASCADE,
  created_by_user_id TEXT REFERENCES users(id) ON DELETE SET NULL,
  created_at TEXT NOT NULL,
  expires_at TEXT NOT NULL,
  used_at TEXT
);

CREATE TABLE person_cairn_preferences (
  user_id TEXT PRIMARY KEY REFERENCES users(id) ON DELETE CASCADE,
  preferences_json TEXT NOT NULL,
  updated_at TEXT NOT NULL
);

CREATE TABLE "personal_access_tokens" (
  id TEXT PRIMARY KEY,
  user_id TEXT NOT NULL REFERENCES users(id) ON DELETE CASCADE,
  name TEXT NOT NULL,
  token_hash TEXT NOT NULL UNIQUE,
  prefix TEXT NOT NULL,
  scope TEXT NOT NULL CHECK (scope IN ('read', 'write', 'admin', 'system')),
  created_at TEXT NOT NULL,
  expires_at TEXT NOT NULL,
  last_used_at TEXT,
  revoked_at TEXT
, restricted BIGINT NOT NULL DEFAULT 0 CHECK (restricted IN (0,1)), mcp BIGINT NOT NULL DEFAULT 0 CHECK (mcp IN (0,1)));

CREATE TABLE personal_token_workspaces (
    token_id TEXT NOT NULL REFERENCES personal_access_tokens(id) ON DELETE CASCADE,
    workspace_id TEXT NOT NULL REFERENCES workspaces(id) ON DELETE CASCADE,
    PRIMARY KEY (token_id, workspace_id)
);

CREATE TABLE workspace_projects (
  id TEXT PRIMARY KEY,
  workspace_id TEXT NOT NULL REFERENCES workspaces(id) ON DELETE CASCADE,
  name TEXT NOT NULL,
  goal TEXT NOT NULL DEFAULT '',
  -- `active`, `on_hold`, `done` or `archived`; archiving keeps the project and its tasks readable
  status TEXT NOT NULL DEFAULT 'active' CHECK (status IN ('active', 'on_hold', 'done', 'archived')),
  owner_user_id TEXT REFERENCES users(id) ON DELETE SET NULL,
  created_by_user_id TEXT REFERENCES users(id) ON DELETE SET NULL,
  -- a calendar date (YYYY-MM-DD): a statement of intent, not a schedule the tasks follow
  target_date TEXT,
  archived_at TEXT,
  created_at TEXT NOT NULL,
  updated_at TEXT NOT NULL
);

CREATE TABLE project_milestones (
  id TEXT PRIMARY KEY,
  project_id TEXT NOT NULL REFERENCES workspace_projects(id) ON DELETE CASCADE,
  workspace_id TEXT NOT NULL REFERENCES workspaces(id) ON DELETE CASCADE,
  name TEXT NOT NULL,
  description TEXT NOT NULL DEFAULT '',
  -- a calendar date (YYYY-MM-DD) in UTC, or none
  due_date TEXT,
  completion_rule TEXT NOT NULL DEFAULT 'all_tasks' CHECK (completion_rule IN ('all_tasks', 'manual')),
  -- set by a person for the `manual` rule; unused by `all_tasks`
  completed_at TEXT,
  created_by_user_id TEXT REFERENCES users(id) ON DELETE SET NULL,
  created_at TEXT NOT NULL,
  updated_at TEXT NOT NULL
);

CREATE TABLE project_references (
  id TEXT PRIMARY KEY,
  project_id TEXT NOT NULL REFERENCES workspace_projects(id) ON DELETE CASCADE,
  workspace_id TEXT NOT NULL REFERENCES workspaces(id) ON DELETE CASCADE,
  -- `memory_card` or `evidence` (a file or pasted note); the target is looked up in this workspace only
  kind TEXT NOT NULL CHECK (kind IN ('memory_card', 'evidence')),
  target_id TEXT NOT NULL,
  note TEXT NOT NULL DEFAULT '',
  added_by_user_id TEXT REFERENCES users(id) ON DELETE SET NULL,
  created_at TEXT NOT NULL,
  UNIQUE (project_id, kind, target_id)
);

CREATE TABLE project_updates (
  id TEXT PRIMARY KEY,
  project_id TEXT NOT NULL REFERENCES workspace_projects(id) ON DELETE CASCADE,
  workspace_id TEXT NOT NULL REFERENCES workspaces(id) ON DELETE CASCADE,
  author_user_id TEXT REFERENCES users(id) ON DELETE SET NULL,
  health TEXT NOT NULL CHECK (health IN ('on_track', 'at_risk', 'blocked')),
  summary TEXT NOT NULL,
  reason TEXT NOT NULL,
  snapshot_json TEXT NOT NULL,
  changes_json TEXT NOT NULL DEFAULT '[]',
  created_at TEXT NOT NULL,
  retracted_at TEXT,
  retracted_by_user_id TEXT REFERENCES users(id) ON DELETE SET NULL
);

CREATE TABLE project_update_links (
  update_id TEXT NOT NULL REFERENCES project_updates(id) ON DELETE CASCADE,
  kind TEXT NOT NULL CHECK (kind IN ('milestone', 'task', 'evidence', 'memory_card')),
  target_id TEXT NOT NULL,
  label TEXT NOT NULL,
  PRIMARY KEY (update_id, kind, target_id)
);

CREATE TABLE provider_settings (
  id TEXT PRIMARY KEY,
  workspace_id TEXT REFERENCES workspaces(id) ON DELETE CASCADE,
  provider_type TEXT NOT NULL,
  name TEXT NOT NULL,
  base_url TEXT,
  model TEXT,
  embedding_model TEXT,
  enabled BIGINT NOT NULL DEFAULT 0,
  metadata_json TEXT NOT NULL DEFAULT '{}',
  created_at TEXT NOT NULL,
  updated_at TEXT NOT NULL
);

CREATE TABLE publications (
  id TEXT PRIMARY KEY,
  workspace_id TEXT NOT NULL REFERENCES workspaces(id) ON DELETE CASCADE,
  slug TEXT NOT NULL UNIQUE,
  title TEXT NOT NULL,
  body_markdown TEXT NOT NULL,
  snapshot_hash TEXT NOT NULL,
  status TEXT NOT NULL DEFAULT 'published' CHECK (status IN ('published', 'withdrawn', 'stale')),
  version BIGINT NOT NULL DEFAULT 1,
  source_artifact_id TEXT REFERENCES artifacts(id) ON DELETE SET NULL,
  published_by_user_id TEXT REFERENCES users(id) ON DELETE SET NULL,
  published_at TEXT NOT NULL,
  updated_at TEXT NOT NULL
);

CREATE TABLE recurring_tasks (
  id TEXT PRIMARY KEY,
  workspace_id TEXT NOT NULL REFERENCES workspaces(id) ON DELETE CASCADE,
  title TEXT NOT NULL,
  description TEXT NOT NULL DEFAULT '',
  priority TEXT NOT NULL DEFAULT 'medium',
  assignee_user_id TEXT REFERENCES users(id) ON DELETE SET NULL,
  project_id TEXT REFERENCES workspace_projects(id) ON DELETE SET NULL,
  -- each task made is due this many days after its occurrence date; none means it has no due date
  due_after_days BIGINT,
  schedule_kind TEXT NOT NULL CHECK (schedule_kind IN ('daily', 'weekly', 'monthly')),
  interval_count BIGINT NOT NULL DEFAULT 1,
  -- weekly: 0 (Monday) to 6 (Sunday); monthly: the day of the month, 1 to 28
  weekday BIGINT,
  day_of_month BIGINT,
  start_date TEXT NOT NULL,
  -- `latest` makes only the newest missed occurrence; `skip` makes an occurrence only on its own day
  missed_policy TEXT NOT NULL DEFAULT 'latest' CHECK (missed_policy IN ('latest', 'skip')),
  status TEXT NOT NULL DEFAULT 'active' CHECK (status IN ('active', 'paused', 'stopped')),
  -- every occurrence up to and including this date has been looked at (made or skipped)
  processed_through TEXT NOT NULL,
  created_by_user_id TEXT REFERENCES users(id) ON DELETE SET NULL,
  created_at TEXT NOT NULL,
  updated_at TEXT NOT NULL,
  stopped_at TEXT
);

CREATE TABLE workflow_states (
  id TEXT PRIMARY KEY,
  workspace_id TEXT NOT NULL REFERENCES workspaces(id) ON DELETE CASCADE,
  name TEXT NOT NULL,
  -- the name in lower case, so two states cannot differ only by case (and none can repeat a built-in name)
  name_key TEXT NOT NULL,
  category TEXT NOT NULL CHECK (category IN ('open', 'in_progress', 'blocked', 'done')),
  position BIGINT NOT NULL DEFAULT 0,
  created_at TEXT NOT NULL,
  updated_at TEXT NOT NULL,
  UNIQUE (workspace_id, name_key)
);

CREATE TABLE workspace_tasks (
  id TEXT PRIMARY KEY,
  workspace_id TEXT NOT NULL REFERENCES workspaces(id) ON DELETE CASCADE,
  title TEXT NOT NULL,
  description TEXT NOT NULL DEFAULT '',
  status TEXT NOT NULL DEFAULT 'open',
  priority TEXT NOT NULL DEFAULT 'medium',
  assignee_user_id TEXT REFERENCES users(id) ON DELETE SET NULL,
  created_by_user_id TEXT NOT NULL REFERENCES users(id) ON DELETE RESTRICT,
  artifact_id TEXT REFERENCES artifacts(id) ON DELETE SET NULL,
  due_at TEXT,
  completed_at TEXT,
  created_at TEXT NOT NULL,
  updated_at TEXT NOT NULL
, project_id TEXT REFERENCES workspace_projects(id) ON DELETE SET NULL, number BIGINT, version BIGINT NOT NULL DEFAULT 1, milestone_id TEXT REFERENCES project_milestones(id) ON DELETE SET NULL, parent_task_id TEXT REFERENCES workspace_tasks(id) ON DELETE SET NULL, state_id TEXT REFERENCES workflow_states(id) ON DELETE RESTRICT);

CREATE TABLE recurring_occurrences (
  recurring_id TEXT NOT NULL REFERENCES recurring_tasks(id) ON DELETE CASCADE,
  occurrence_date TEXT NOT NULL,
  outcome TEXT NOT NULL CHECK (outcome IN ('created', 'skipped')),
  task_id TEXT REFERENCES workspace_tasks(id) ON DELETE SET NULL,
  created_at TEXT NOT NULL,
  PRIMARY KEY (recurring_id, occurrence_date)
);

CREATE TABLE refresh_tokens (
  token_hash TEXT PRIMARY KEY,
  user_id TEXT NOT NULL,
  created_at TEXT NOT NULL,
  expires_at TEXT NOT NULL,
  revoked_at TEXT
, revoked_reason TEXT, replaced_at TEXT, idp_issuer TEXT, idp_sid TEXT, reauth_by TEXT);

CREATE TABLE repo_credentials (
  source_id TEXT PRIMARY KEY REFERENCES sources(id) ON DELETE CASCADE,
  kind TEXT NOT NULL CHECK (kind IN ('token', 'deploy_key')),
  username TEXT,
  sealed_secret TEXT NOT NULL,
  created_by_user_id TEXT REFERENCES users(id) ON DELETE SET NULL,
  created_at TEXT NOT NULL,
  updated_at TEXT NOT NULL
);

CREATE TABLE repo_files (
  source_id TEXT NOT NULL REFERENCES sources(id) ON DELETE CASCADE,
  path TEXT NOT NULL,
  artifact_id TEXT NOT NULL REFERENCES artifacts(id) ON DELETE CASCADE,
  blob_sha TEXT NOT NULL,
  commit_sha TEXT NOT NULL,
  removed_at TEXT,
  updated_at TEXT NOT NULL, last_author TEXT, last_authored_at TEXT, last_change_commit TEXT,
  PRIMARY KEY (source_id, path)
);

CREATE TABLE repo_webhooks (
  source_id TEXT PRIMARY KEY REFERENCES sources(id) ON DELETE CASCADE,
  sealed_secret TEXT NOT NULL,
  created_by_user_id TEXT REFERENCES users(id) ON DELETE SET NULL,
  created_at TEXT NOT NULL,
  last_received_at TEXT
);

CREATE TABLE review_assignments (
  item_kind TEXT NOT NULL CHECK (item_kind IN ('evidence', 'memory_card')),
  item_id TEXT NOT NULL,
  workspace_id TEXT NOT NULL REFERENCES workspaces(id) ON DELETE CASCADE,
  reviewer_user_id TEXT REFERENCES users(id) ON DELETE SET NULL,
  reviewer_label TEXT,
  next_review_at TEXT,
  last_reviewed_at TEXT,
  assigned_by_user_id TEXT REFERENCES users(id) ON DELETE SET NULL,
  updated_at TEXT NOT NULL,
  PRIMARY KEY (item_kind, item_id)
);

CREATE TABLE review_reminders (
  item_kind TEXT NOT NULL,
  item_id TEXT NOT NULL,
  user_id TEXT NOT NULL REFERENCES users(id) ON DELETE CASCADE,
  workspace_id TEXT NOT NULL REFERENCES workspaces(id) ON DELETE CASCADE,
  due_at TEXT,
  last_sent_at TEXT NOT NULL,
  PRIMARY KEY (item_kind, item_id, user_id)
);

CREATE TABLE review_snoozes (
  user_id TEXT NOT NULL REFERENCES users(id) ON DELETE CASCADE,
  workspace_id TEXT NOT NULL REFERENCES workspaces(id) ON DELETE CASCADE,
  item_kind TEXT NOT NULL,
  item_id TEXT NOT NULL,
  until TEXT NOT NULL,
  created_at TEXT NOT NULL,
  PRIMARY KEY (user_id, workspace_id, item_kind, item_id)
);

CREATE TABLE saved_task_views (
  id TEXT PRIMARY KEY,
  workspace_id TEXT NOT NULL REFERENCES workspaces(id) ON DELETE CASCADE,
  owner_user_id TEXT NOT NULL REFERENCES users(id) ON DELETE CASCADE,
  name TEXT NOT NULL,
  query_json TEXT NOT NULL,
  shared BIGINT NOT NULL DEFAULT 0,
  created_at TEXT NOT NULL,
  updated_at TEXT NOT NULL
);

CREATE TABLE "search_feedback" (
  id TEXT PRIMARY KEY,
  workspace_id TEXT NOT NULL REFERENCES workspaces(id) ON DELETE CASCADE,
  user_id TEXT REFERENCES users(id) ON DELETE SET NULL,
  kind TEXT NOT NULL CHECK (kind IN ('no_answer', 'unhelpful_result', 'wrong_answer')),
  query TEXT NOT NULL,
  artifact_id TEXT REFERENCES artifacts(id) ON DELETE SET NULL,
  note TEXT NOT NULL DEFAULT '',
  status TEXT NOT NULL DEFAULT 'open' CHECK (status IN ('open', 'resolved', 'declined')),
  resolution_kind TEXT CHECK (resolution_kind IN ('evidence', 'memory_card')),
  resolution_id TEXT,
  resolved_by_user_id TEXT REFERENCES users(id) ON DELETE SET NULL,
  resolved_note TEXT NOT NULL DEFAULT '',
  resolved_at TEXT,
  created_at TEXT NOT NULL
);

CREATE TABLE server_setup (
  id BIGINT PRIMARY KEY CHECK (id = 1),
  admin_user_id TEXT REFERENCES users(id) ON DELETE SET NULL,
  admin_created_at TEXT,
  completed_at TEXT,
  completed_by_user_id TEXT REFERENCES users(id) ON DELETE SET NULL
);

CREATE TABLE sqlite_sequence(name,seq);

CREATE TABLE symbols (
  id TEXT PRIMARY KEY,
  artifact_id TEXT NOT NULL REFERENCES artifacts(id) ON DELETE CASCADE,
  workspace_id TEXT NOT NULL REFERENCES workspaces(id) ON DELETE CASCADE,
  kind TEXT NOT NULL,
  name TEXT NOT NULL,
  signature TEXT,
  start_line BIGINT,
  end_line BIGINT,
  metadata_json TEXT NOT NULL DEFAULT '{}'
);

CREATE TABLE system_admin_promotions (
  email TEXT PRIMARY KEY,
  first_seen_at TEXT NOT NULL,
  user_id TEXT,
  promoted_at TEXT
);

CREATE TABLE system_audit_events (
  id TEXT PRIMARY KEY,
  created_at TEXT NOT NULL,
  actor_user_id TEXT REFERENCES users(id) ON DELETE SET NULL,
  action TEXT NOT NULL,
  detail TEXT NOT NULL
, seq BIGINT, prev_hash TEXT, hash TEXT, actor_sealed TEXT);

CREATE TABLE system_settings (
  key TEXT PRIMARY KEY,
  value_json TEXT NOT NULL,
  updated_at TEXT NOT NULL,
  updated_by_user_id TEXT REFERENCES users(id) ON DELETE SET NULL
);

CREATE TABLE task_comments (
  id TEXT PRIMARY KEY,
  task_id TEXT NOT NULL REFERENCES workspace_tasks(id) ON DELETE CASCADE,
  workspace_id TEXT NOT NULL REFERENCES workspaces(id) ON DELETE CASCADE,
  author_user_id TEXT REFERENCES users(id) ON DELETE SET NULL,
  body TEXT NOT NULL,
  created_at TEXT NOT NULL,
  updated_at TEXT NOT NULL
);

CREATE TABLE task_dependencies (
  id TEXT PRIMARY KEY,
  workspace_id TEXT NOT NULL REFERENCES workspaces(id) ON DELETE CASCADE,
  blocker_task_id TEXT NOT NULL REFERENCES workspace_tasks(id) ON DELETE CASCADE,
  blocked_task_id TEXT NOT NULL REFERENCES workspace_tasks(id) ON DELETE CASCADE,
  created_by_user_id TEXT REFERENCES users(id) ON DELETE SET NULL,
  created_at TEXT NOT NULL,
  UNIQUE (blocker_task_id, blocked_task_id),
  CHECK (blocker_task_id != blocked_task_id)
);

CREATE TABLE task_imports (
  workspace_id TEXT NOT NULL REFERENCES workspaces(id) ON DELETE CASCADE,
  source_key TEXT NOT NULL,
  task_id TEXT REFERENCES workspace_tasks(id) ON DELETE SET NULL,
  imported_by_user_id TEXT REFERENCES users(id) ON DELETE SET NULL,
  imported_at TEXT NOT NULL,
  PRIMARY KEY (workspace_id, source_key)
);

CREATE TABLE task_labels (
  id TEXT PRIMARY KEY,
  workspace_id TEXT NOT NULL REFERENCES workspaces(id) ON DELETE CASCADE,
  name TEXT NOT NULL,
  -- the name in lower case, so two labels cannot differ only by case
  name_key TEXT NOT NULL,
  color TEXT NOT NULL,
  created_at TEXT NOT NULL,
  updated_at TEXT NOT NULL,
  UNIQUE (workspace_id, name_key)
);

CREATE TABLE task_label_links (
  task_id TEXT NOT NULL REFERENCES workspace_tasks(id) ON DELETE CASCADE,
  label_id TEXT NOT NULL REFERENCES task_labels(id) ON DELETE CASCADE,
  created_at TEXT NOT NULL,
  PRIMARY KEY (task_id, label_id)
);

CREATE TABLE task_references (
  id TEXT PRIMARY KEY,
  task_id TEXT NOT NULL REFERENCES workspace_tasks(id) ON DELETE CASCADE,
  workspace_id TEXT NOT NULL REFERENCES workspaces(id) ON DELETE CASCADE,
  -- `evidence` (a file or pasted note) or `memory_card`; the target is looked up in this workspace only
  kind TEXT NOT NULL CHECK (kind IN ('evidence', 'memory_card')),
  target_id TEXT NOT NULL,
  note TEXT NOT NULL DEFAULT '',
  added_by_user_id TEXT REFERENCES users(id) ON DELETE SET NULL,
  created_at TEXT NOT NULL,
  UNIQUE (task_id, kind, target_id)
);

CREATE TABLE task_reminders (
  task_id TEXT NOT NULL REFERENCES workspace_tasks(id) ON DELETE CASCADE,
  user_id TEXT NOT NULL REFERENCES users(id) ON DELETE CASCADE,
  workspace_id TEXT NOT NULL REFERENCES workspaces(id) ON DELETE CASCADE,
  kind TEXT NOT NULL CHECK (kind IN ('due', 'overdue')),
  due_key TEXT NOT NULL,
  sent_at TEXT NOT NULL,
  PRIMARY KEY (task_id, user_id, kind)
);

CREATE TABLE task_watchers (
  task_id TEXT NOT NULL REFERENCES workspace_tasks(id) ON DELETE CASCADE,
  user_id TEXT NOT NULL REFERENCES users(id) ON DELETE CASCADE,
  -- `watching` follows the task; `muted` stops the optional notices even for its creator and assignee
  mode TEXT NOT NULL CHECK (mode IN ('watching', 'muted')),
  created_at TEXT NOT NULL,
  PRIMARY KEY (task_id, user_id)
);

CREATE TABLE trash_items (
  id TEXT PRIMARY KEY,
  workspace_id TEXT NOT NULL REFERENCES workspaces(id) ON DELETE CASCADE,
  kind TEXT NOT NULL CHECK (kind IN ('memory_card', 'artifact')),
  item_id TEXT NOT NULL,
  title TEXT NOT NULL,
  payload_json TEXT NOT NULL,
  content_hash TEXT,
  deleted_by_user_id TEXT REFERENCES users(id) ON DELETE SET NULL,
  deleted_at TEXT NOT NULL,
  expires_at TEXT NOT NULL
);

CREATE TABLE user_avatars (
  user_id TEXT PRIMARY KEY REFERENCES users(id) ON DELETE CASCADE,
  content_type TEXT NOT NULL CHECK(content_type IN ('image/png', 'image/jpeg', 'image/webp')),
  data BYTEA NOT NULL,
  updated_at TEXT NOT NULL
);

CREATE TABLE user_mfa (
    user_id TEXT PRIMARY KEY REFERENCES users(id) ON DELETE CASCADE,
    secret TEXT NOT NULL,
    enabled BIGINT NOT NULL DEFAULT 0 CHECK (enabled IN (0,1)),
    last_step BIGINT NOT NULL DEFAULT 0,
    created_at TEXT NOT NULL,
    confirmed_at TEXT
);

CREATE TABLE user_recovery_codes (
    user_id TEXT NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    code_hash TEXT NOT NULL,
    used_at TEXT,
    PRIMARY KEY (user_id, code_hash)
);

CREATE TABLE webhook_deliveries (
  id TEXT PRIMARY KEY,
  source_id TEXT NOT NULL REFERENCES sources(id) ON DELETE CASCADE,
  received_at TEXT NOT NULL,
  -- github, gitlab, other, or resend for a call made from the page
  sender TEXT NOT NULL,
  event TEXT NOT NULL,
  -- the sender's own id for the call; empty when it gives none
  delivery_id TEXT NOT NULL DEFAULT '',
  -- queued, absorbed (a sync was already running), ignored, pong or failed
  outcome TEXT NOT NULL,
  reason TEXT NOT NULL DEFAULT '',
  resent_at TEXT,
  resent_by_user_id TEXT REFERENCES users(id) ON DELETE SET NULL
);

CREATE TABLE workspace_ability_off (
  workspace_id TEXT NOT NULL REFERENCES workspaces(id) ON DELETE CASCADE,
  ability_id TEXT NOT NULL REFERENCES cairn_abilities(id) ON DELETE CASCADE,
  turned_off_at TEXT NOT NULL,
  turned_off_by TEXT REFERENCES users(id) ON DELETE SET NULL,
  PRIMARY KEY (workspace_id, ability_id)
);

CREATE TABLE workspace_activity (
  id TEXT PRIMARY KEY,
  workspace_id TEXT NOT NULL REFERENCES workspaces(id) ON DELETE CASCADE,
  actor_user_id TEXT REFERENCES users(id) ON DELETE SET NULL,
  action TEXT NOT NULL,
  subject_type TEXT NOT NULL,
  subject_id TEXT,
  summary TEXT NOT NULL,
  created_at TEXT NOT NULL
);

CREATE TABLE workspace_ai_limits (
  workspace_id TEXT PRIMARY KEY REFERENCES workspaces(id) ON DELETE CASCADE,
  daily_calls BIGINT NOT NULL CHECK (daily_calls >= 0),
  updated_by_user_id TEXT REFERENCES users(id) ON DELETE SET NULL,
  updated_at TEXT NOT NULL
);

CREATE TABLE workspace_cairn_settings (
  workspace_id TEXT PRIMARY KEY REFERENCES workspaces(id) ON DELETE CASCADE,
  policy_json TEXT NOT NULL DEFAULT '{}',
  version BIGINT NOT NULL DEFAULT 1,
  updated_at TEXT NOT NULL,
  updated_by TEXT REFERENCES users(id) ON DELETE SET NULL
);

CREATE TABLE workspace_health_actions (
  id TEXT PRIMARY KEY,
  workspace_id TEXT NOT NULL REFERENCES workspaces(id) ON DELETE CASCADE,
  fingerprint TEXT NOT NULL,
  detector TEXT NOT NULL,
  action TEXT NOT NULL,
  actor_user_id TEXT REFERENCES users(id) ON DELETE SET NULL,
  created_at TEXT NOT NULL
);

CREATE TABLE workspace_membership_removals (
  workspace_id TEXT NOT NULL REFERENCES workspaces(id) ON DELETE CASCADE,
  user_id TEXT NOT NULL REFERENCES users(id) ON DELETE CASCADE,
  removed_at TEXT NOT NULL,
  PRIMARY KEY (workspace_id, user_id)
);

CREATE TABLE workspace_memberships (
  workspace_id TEXT NOT NULL REFERENCES workspaces(id) ON DELETE CASCADE,
  user_id TEXT NOT NULL REFERENCES users(id) ON DELETE CASCADE,
  role TEXT NOT NULL CHECK(role IN ('owner', 'admin', 'member', 'viewer')),
  created_at TEXT NOT NULL,
  updated_at TEXT NOT NULL, origin TEXT NOT NULL DEFAULT 'direct' CHECK (origin IN ('organization', 'direct')), expires_at TEXT, expiry_noted_at TEXT,
  PRIMARY KEY (workspace_id, user_id)
);

CREATE TABLE workspace_notifications (
  id TEXT PRIMARY KEY,
  user_id TEXT NOT NULL REFERENCES users(id) ON DELETE CASCADE,
  workspace_id TEXT REFERENCES workspaces(id) ON DELETE CASCADE,
  notification_type TEXT NOT NULL,
  title TEXT NOT NULL,
  body TEXT NOT NULL,
  href TEXT NOT NULL,
  read_at TEXT,
  created_at TEXT NOT NULL
);

CREATE TABLE workspace_organizations (
  workspace_id TEXT PRIMARY KEY REFERENCES workspaces(id) ON DELETE CASCADE,
  organization_id TEXT NOT NULL REFERENCES organizations(id) ON DELETE CASCADE
, access_policy TEXT NOT NULL DEFAULT 'shared' CHECK (access_policy IN ('shared', 'restricted')));

CREATE TABLE workspace_saved_searches (
  id TEXT PRIMARY KEY,
  workspace_id TEXT NOT NULL REFERENCES workspaces(id) ON DELETE CASCADE,
  created_by_user_id TEXT NOT NULL REFERENCES users(id) ON DELETE RESTRICT,
  name TEXT NOT NULL,
  query TEXT NOT NULL,
  artifact_types_json TEXT NOT NULL DEFAULT '[]',
  languages_json TEXT NOT NULL DEFAULT '[]',
  source_ids_json TEXT NOT NULL DEFAULT '[]',
  result_limit BIGINT NOT NULL DEFAULT 20,
  created_at TEXT NOT NULL,
  updated_at TEXT NOT NULL
, shared BIGINT NOT NULL DEFAULT 1 CHECK (shared IN (0, 1)));

CREATE TABLE workspace_task_checklist_items (
  id TEXT PRIMARY KEY,
  task_id TEXT NOT NULL REFERENCES workspace_tasks(id) ON DELETE CASCADE,
  workspace_id TEXT NOT NULL REFERENCES workspaces(id) ON DELETE CASCADE,
  created_by_user_id TEXT NOT NULL REFERENCES users(id) ON DELETE RESTRICT,
  body TEXT NOT NULL,
  position BIGINT NOT NULL DEFAULT 0,
  completed_at TEXT,
  completed_by_user_id TEXT REFERENCES users(id) ON DELETE SET NULL,
  created_at TEXT NOT NULL,
  updated_at TEXT NOT NULL
);

CREATE TABLE workspace_task_counters (
  workspace_id TEXT PRIMARY KEY REFERENCES workspaces(id) ON DELETE CASCADE,
  last_number BIGINT NOT NULL
);

CREATE TABLE workspace_task_tombstones (
  workspace_id TEXT NOT NULL REFERENCES workspaces(id) ON DELETE CASCADE,
  number BIGINT NOT NULL,
  deleted_at TEXT NOT NULL,
  PRIMARY KEY (workspace_id, number)
);

CREATE UNIQUE INDEX IF NOT EXISTS cairn_briefs_one_approved ON cairn_briefs (workspace_id) WHERE state = 'approved';
CREATE UNIQUE INDEX IF NOT EXISTS cairn_briefs_one_open_draft ON cairn_briefs (workspace_id) WHERE state IN ('preparing', 'ready');
CREATE INDEX IF NOT EXISTS identity_flows_expiry ON identity_flows(expires_at);
CREATE INDEX IF NOT EXISTS idx_agent_conversation_shares_workspace ON agent_conversation_shares(workspace_id, shared_at DESC);
CREATE INDEX IF NOT EXISTS idx_agent_corrections_owner
  ON agent_corrections(workspace_id, user_id, state, created_at DESC);
CREATE INDEX IF NOT EXISTS idx_agent_personal_memory_user ON agent_personal_memory(user_id, updated_at DESC);
CREATE INDEX IF NOT EXISTS idx_agent_routines_due ON agent_routines(state, next_run_date);
CREATE INDEX IF NOT EXISTS idx_agent_routines_workspace ON agent_routines(workspace_id, created_at);
CREATE INDEX IF NOT EXISTS idx_agent_runs_started ON agent_runs(started_at);
CREATE INDEX IF NOT EXISTS idx_agent_runs_turn ON agent_runs(turn_id);
CREATE INDEX IF NOT EXISTS idx_agent_upkeep_findings_open ON agent_upkeep_findings(workspace_id, state, created_at);
CREATE INDEX IF NOT EXISTS idx_artifact_comments_artifact_created
  ON artifact_comments(artifact_id, created_at ASC);
CREATE INDEX IF NOT EXISTS idx_artifact_comments_workspace_created
  ON artifact_comments(workspace_id, created_at DESC);
CREATE INDEX IF NOT EXISTS idx_artifact_lifecycle_events_artifact
  ON artifact_lifecycle_events(artifact_id, created_at DESC);
CREATE INDEX IF NOT EXISTS idx_artifact_lifecycle_workspace_status
  ON artifact_lifecycle(workspace_id, status, updated_at DESC);
CREATE INDEX IF NOT EXISTS idx_artifact_mentions_to ON artifact_mentions (to_artifact_id);
CREATE INDEX IF NOT EXISTS idx_artifact_versions_hash ON artifact_versions (content_hash);
CREATE INDEX IF NOT EXISTS idx_artifacts_content_hash ON artifacts(content_hash);
CREATE INDEX IF NOT EXISTS idx_artifacts_path ON artifacts(path);
CREATE INDEX IF NOT EXISTS idx_artifacts_source_id ON artifacts(source_id);
CREATE INDEX IF NOT EXISTS idx_artifacts_workspace_id ON artifacts(workspace_id);
CREATE INDEX IF NOT EXISTS idx_artifacts_workspace_updated ON artifacts(workspace_id, updated_at DESC, path ASC);
CREATE INDEX IF NOT EXISTS idx_assistant_conversations_owner
  ON assistant_conversations(workspace_id, user_id, updated_at DESC);
CREATE UNIQUE INDEX IF NOT EXISTS idx_assistant_turns_position
  ON assistant_turns(conversation_id, position);
CREATE INDEX IF NOT EXISTS idx_blobs_created_at ON blobs (created_at);
CREATE UNIQUE INDEX IF NOT EXISTS idx_cairn_abilities_org_command ON cairn_abilities(organization_id, command) WHERE organization_id IS NOT NULL;
CREATE INDEX IF NOT EXISTS idx_cairn_abilities_playbook ON cairn_abilities(source_playbook_id) WHERE source_playbook_id IS NOT NULL;
CREATE UNIQUE INDEX IF NOT EXISTS idx_cairn_abilities_workspace_command ON cairn_abilities(workspace_id, command) WHERE workspace_id IS NOT NULL;
CREATE INDEX IF NOT EXISTS idx_cairn_models_connection ON cairn_models(connection_id);
CREATE INDEX IF NOT EXISTS idx_chat_destinations_workspace ON chat_destinations (workspace_id);
CREATE INDEX IF NOT EXISTS idx_chunk_embeddings_workspace_id ON chunk_embeddings(workspace_id);
CREATE INDEX IF NOT EXISTS idx_chunks_artifact_id ON chunks(artifact_id);
CREATE INDEX IF NOT EXISTS idx_chunks_content_hash ON chunks(content_hash);
CREATE INDEX IF NOT EXISTS idx_chunks_workspace_id ON chunks(workspace_id);
CREATE UNIQUE INDEX IF NOT EXISTS idx_connector_items_artifact ON connector_items (artifact_id);
CREATE INDEX IF NOT EXISTS idx_connector_quarantine_workspace ON connector_quarantine (workspace_id);
CREATE INDEX IF NOT EXISTS idx_directory_imports_artifact ON directory_imports (artifact_id);
CREATE INDEX IF NOT EXISTS idx_email_verifications_user ON email_verifications (user_id);
CREATE INDEX IF NOT EXISTS idx_folders_workspace ON folders (workspace_id, parent_id);
CREATE INDEX IF NOT EXISTS idx_indexing_jobs_kind ON indexing_jobs(kind);
CREATE INDEX IF NOT EXISTS idx_indexing_jobs_status ON indexing_jobs(status);
CREATE INDEX IF NOT EXISTS idx_indexing_jobs_status_updated ON indexing_jobs (status, updated_at);
CREATE INDEX IF NOT EXISTS idx_indexing_jobs_workspace_id ON indexing_jobs(workspace_id);
CREATE INDEX IF NOT EXISTS idx_indexing_jobs_workspace_status
  ON indexing_jobs(workspace_id, status);
CREATE INDEX IF NOT EXISTS idx_invitations_expires ON invitations (expires_at);
CREATE INDEX IF NOT EXISTS idx_invitations_target ON invitations (target_type, target_id);
CREATE INDEX IF NOT EXISTS idx_links_from ON links(from_type, from_id);
CREATE INDEX IF NOT EXISTS idx_links_to ON links(to_type, to_id);
CREATE INDEX IF NOT EXISTS idx_links_workspace_id ON links(workspace_id);
CREATE INDEX IF NOT EXISTS idx_mail_outbox_created ON mail_outbox (created_at);
CREATE INDEX IF NOT EXISTS idx_mail_outbox_due ON mail_outbox (status, next_attempt_at);
CREATE INDEX IF NOT EXISTS idx_memory_card_approvals_card ON memory_card_approvals (card_id, revision, id);
CREATE INDEX IF NOT EXISTS idx_memory_card_imported_approvals_card ON memory_card_imported_approvals (card_id, id);
CREATE INDEX IF NOT EXISTS idx_memory_cards_workspace_id ON memory_cards(workspace_id);
CREATE INDEX IF NOT EXISTS idx_organization_memberships_user_id
  ON organization_memberships(user_id);
CREATE INDEX IF NOT EXISTS idx_organization_templates_template ON organization_templates (template_id, version);
CREATE INDEX IF NOT EXISTS idx_outbound_deliveries_due ON outbound_deliveries (status, next_attempt_at);
CREATE INDEX IF NOT EXISTS idx_outbound_deliveries_endpoint ON outbound_deliveries (endpoint_id, created_at DESC);
CREATE INDEX IF NOT EXISTS idx_outbound_endpoints_workspace ON outbound_endpoints (workspace_id);
CREATE INDEX IF NOT EXISTS idx_password_resets_expires ON password_resets (expires_at);
CREATE INDEX IF NOT EXISTS idx_password_resets_user ON password_resets (user_id);
CREATE INDEX IF NOT EXISTS idx_personal_access_tokens_user ON personal_access_tokens (user_id);
CREATE INDEX IF NOT EXISTS idx_personal_token_workspaces_workspace ON personal_token_workspaces(workspace_id);
CREATE INDEX IF NOT EXISTS idx_project_milestones_project ON project_milestones (project_id, due_date);
CREATE INDEX IF NOT EXISTS idx_project_references_target ON project_references (workspace_id, kind, target_id);
CREATE INDEX IF NOT EXISTS idx_project_updates_project ON project_updates (project_id, created_at DESC);
CREATE INDEX IF NOT EXISTS idx_provider_settings_workspace_id ON provider_settings(workspace_id);
CREATE INDEX IF NOT EXISTS idx_publications_source ON publications (source_artifact_id);
CREATE INDEX IF NOT EXISTS idx_publications_workspace ON publications (workspace_id, status);
CREATE INDEX IF NOT EXISTS idx_recurring_tasks_workspace ON recurring_tasks (workspace_id, status);
CREATE INDEX IF NOT EXISTS idx_refresh_tokens_expires_at ON refresh_tokens (expires_at);
CREATE INDEX IF NOT EXISTS idx_refresh_tokens_user ON refresh_tokens (user_id);
CREATE UNIQUE INDEX IF NOT EXISTS idx_repo_files_artifact ON repo_files (artifact_id);
CREATE INDEX IF NOT EXISTS idx_repo_files_source_blob ON repo_files (source_id, blob_sha);
CREATE INDEX IF NOT EXISTS idx_review_assignments_reviewer ON review_assignments (reviewer_user_id);
CREATE INDEX IF NOT EXISTS idx_review_assignments_workspace_due ON review_assignments (workspace_id, next_review_at);
CREATE INDEX IF NOT EXISTS idx_saved_search_visibility
  ON workspace_saved_searches(workspace_id, shared, created_by_user_id, updated_at DESC);
CREATE INDEX IF NOT EXISTS idx_saved_task_views_workspace ON saved_task_views (workspace_id, owner_user_id);
CREATE INDEX IF NOT EXISTS idx_search_feedback_user ON search_feedback (user_id, workspace_id);
CREATE INDEX IF NOT EXISTS idx_search_feedback_workspace ON search_feedback (workspace_id, status, created_at);
CREATE INDEX IF NOT EXISTS idx_sources_workspace_id ON sources(workspace_id);
CREATE INDEX IF NOT EXISTS idx_symbols_artifact_id ON symbols(artifact_id);
CREATE INDEX IF NOT EXISTS idx_symbols_name ON symbols(name);
CREATE INDEX IF NOT EXISTS idx_symbols_workspace_id ON symbols(workspace_id);
CREATE INDEX IF NOT EXISTS idx_system_audit_events_created_at ON system_audit_events (created_at);
CREATE UNIQUE INDEX IF NOT EXISTS idx_system_audit_events_seq ON system_audit_events (seq);
CREATE INDEX IF NOT EXISTS idx_task_comments_task ON task_comments (task_id, created_at);
CREATE INDEX IF NOT EXISTS idx_task_dependencies_blocked ON task_dependencies (blocked_task_id);
CREATE INDEX IF NOT EXISTS idx_task_dependencies_blocker ON task_dependencies (blocker_task_id);
CREATE INDEX IF NOT EXISTS idx_task_label_links_label ON task_label_links (label_id);
CREATE INDEX IF NOT EXISTS idx_task_references_target ON task_references (workspace_id, kind, target_id);
CREATE INDEX IF NOT EXISTS idx_trash_items_content ON trash_items (content_hash);
CREATE INDEX IF NOT EXISTS idx_trash_items_item ON trash_items (kind, item_id);
CREATE INDEX IF NOT EXISTS idx_trash_items_workspace ON trash_items (workspace_id, deleted_at);
CREATE INDEX IF NOT EXISTS idx_webhook_deliveries_source ON webhook_deliveries (source_id, received_at DESC);
CREATE INDEX IF NOT EXISTS idx_workspace_activity_created_at ON workspace_activity (created_at);
CREATE INDEX IF NOT EXISTS idx_workspace_activity_workspace_created
  ON workspace_activity(workspace_id, created_at DESC);
CREATE INDEX IF NOT EXISTS idx_workspace_health_actions_workspace
  ON workspace_health_actions(workspace_id, fingerprint);
CREATE INDEX IF NOT EXISTS idx_workspace_memberships_user_id
  ON workspace_memberships(user_id);
CREATE INDEX IF NOT EXISTS idx_workspace_notifications_user_created
  ON workspace_notifications(user_id, read_at, created_at DESC);
CREATE INDEX IF NOT EXISTS idx_workspace_organizations_organization_id
  ON workspace_organizations(organization_id);
CREATE INDEX IF NOT EXISTS idx_workspace_projects_workspace ON workspace_projects (workspace_id, status, updated_at DESC);
CREATE INDEX IF NOT EXISTS idx_workspace_saved_searches_workspace
  ON workspace_saved_searches(workspace_id, updated_at DESC);
CREATE INDEX IF NOT EXISTS idx_workspace_task_checklist_items_task
  ON workspace_task_checklist_items(task_id, position, created_at);
CREATE INDEX IF NOT EXISTS idx_workspace_tasks_assignee
  ON workspace_tasks(assignee_user_id, status, due_at);
CREATE INDEX IF NOT EXISTS idx_workspace_tasks_milestone ON workspace_tasks (milestone_id, status);
CREATE UNIQUE INDEX IF NOT EXISTS idx_workspace_tasks_number ON workspace_tasks (workspace_id, number);
CREATE INDEX IF NOT EXISTS idx_workspace_tasks_parent ON workspace_tasks (parent_task_id);
CREATE INDEX IF NOT EXISTS idx_workspace_tasks_project ON workspace_tasks (project_id, status);
CREATE INDEX IF NOT EXISTS idx_workspace_tasks_state ON workspace_tasks (state_id);
CREATE INDEX IF NOT EXISTS idx_workspace_tasks_workspace_status
  ON workspace_tasks(workspace_id, status, updated_at DESC);

CREATE UNIQUE INDEX IF NOT EXISTS idx_users_email_lower ON users (lower(email));
