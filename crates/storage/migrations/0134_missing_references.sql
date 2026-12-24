-- The references between tables that no constraint declared (V0.12.124). What pointed at something gone is cleaned first: a row
-- that means nothing without it goes, and an optional reference is emptied. The id columns that still have no constraint are
-- listed with their reason in `every_id_column_has_a_constraint_or_a_reason`.
-- SQLite adds a constraint by making the table again. `folders` is named by a routine and by a view, so the routines' folders are put
-- aside and the view is made again.
CREATE TEMP TABLE routine_folders AS SELECT id, event_folder_id FROM agent_routines WHERE event_folder_id IS NOT NULL;
DROP VIEW knowledge_edges;

CREATE TABLE folders_new (
  id TEXT PRIMARY KEY,
  workspace_id TEXT NOT NULL REFERENCES workspaces(id) ON DELETE CASCADE,
  parent_id TEXT REFERENCES folders_new(id) ON DELETE CASCADE,
  name TEXT NOT NULL,
  created_by TEXT REFERENCES users(id) ON DELETE SET NULL,
  created_at TEXT NOT NULL
);
INSERT INTO folders_new (id, workspace_id, parent_id, name, created_by, created_at)
SELECT id, workspace_id, CASE WHEN parent_id IN (SELECT id FROM folders WHERE workspace_id IN (SELECT id FROM workspaces)) THEN parent_id END, name, CASE WHEN created_by IN (SELECT id FROM users) THEN created_by END, created_at
FROM folders WHERE workspace_id IN (SELECT id FROM workspaces);
DROP TABLE folders;
ALTER TABLE folders_new RENAME TO folders;
CREATE INDEX idx_folders_workspace ON folders (workspace_id, parent_id);

CREATE TABLE refresh_tokens_new (
  token_hash TEXT PRIMARY KEY,
  user_id TEXT NOT NULL REFERENCES users(id) ON DELETE CASCADE,
  created_at TEXT NOT NULL,
  expires_at TEXT NOT NULL,
  revoked_at TEXT,
  revoked_reason TEXT,
  replaced_at TEXT,
  idp_issuer TEXT,
  idp_sid TEXT,
  reauth_by TEXT
);
INSERT INTO refresh_tokens_new (token_hash, user_id, created_at, expires_at, revoked_at, revoked_reason, replaced_at, idp_issuer, idp_sid, reauth_by)
SELECT token_hash, user_id, created_at, expires_at, revoked_at, revoked_reason, replaced_at, idp_issuer, idp_sid, reauth_by
FROM refresh_tokens WHERE user_id IN (SELECT id FROM users);
DROP TABLE refresh_tokens;
ALTER TABLE refresh_tokens_new RENAME TO refresh_tokens;
CREATE INDEX idx_refresh_tokens_user ON refresh_tokens (user_id);
CREATE INDEX idx_refresh_tokens_expires_at ON refresh_tokens (expires_at);

CREATE TABLE artifact_index_failures_new (
  artifact_id TEXT PRIMARY KEY REFERENCES artifacts(id) ON DELETE CASCADE,
  message TEXT NOT NULL,
  attempts INTEGER NOT NULL,
  failed_at TEXT NOT NULL
);
INSERT INTO artifact_index_failures_new (artifact_id, message, attempts, failed_at)
SELECT artifact_id, message, attempts, failed_at
FROM artifact_index_failures WHERE artifact_id IN (SELECT id FROM artifacts);
DROP TABLE artifact_index_failures;
ALTER TABLE artifact_index_failures_new RENAME TO artifact_index_failures;

CREATE TABLE agent_upkeep_findings_new (
  id TEXT PRIMARY KEY,
  workspace_id TEXT NOT NULL REFERENCES workspaces(id) ON DELETE CASCADE,
  -- possible_contradiction, unanswered_question or unused_playbook
  kind TEXT NOT NULL,
  -- Stable for the same facts, so a finding that was resolved is not raised again.
  fingerprint TEXT NOT NULL,
  title TEXT NOT NULL,
  detail TEXT NOT NULL,
  evidence TEXT NOT NULL DEFAULT '',
  artifact_id TEXT REFERENCES artifacts(id) ON DELETE SET NULL,
  state TEXT NOT NULL DEFAULT 'open' CHECK (state IN ('open', 'resolved')),
  created_at TEXT NOT NULL,
  UNIQUE (workspace_id, fingerprint)
);
INSERT INTO agent_upkeep_findings_new (id, workspace_id, kind, fingerprint, title, detail, evidence, artifact_id, state, created_at)
SELECT id, workspace_id, kind, fingerprint, title, detail, evidence, CASE WHEN artifact_id IN (SELECT id FROM artifacts) THEN artifact_id END, state, created_at
FROM agent_upkeep_findings;
DROP TABLE agent_upkeep_findings;
ALTER TABLE agent_upkeep_findings_new RENAME TO agent_upkeep_findings;
CREATE INDEX idx_agent_upkeep_findings_open ON agent_upkeep_findings(workspace_id, state, created_at);

CREATE TABLE indexing_jobs_new (
  id TEXT PRIMARY KEY,
  workspace_id TEXT NOT NULL REFERENCES workspaces(id) ON DELETE CASCADE,
  source_id TEXT REFERENCES sources(id) ON DELETE CASCADE,
  status TEXT NOT NULL,
  stage TEXT NOT NULL,
  progress_current INTEGER NOT NULL DEFAULT 0,
  progress_total INTEGER,
  error_message TEXT,
  created_at TEXT NOT NULL,
  updated_at TEXT NOT NULL,
  kind TEXT NOT NULL DEFAULT 'indexing',
  cancel_requested INTEGER NOT NULL DEFAULT 0,
  started_by TEXT REFERENCES users(id) ON DELETE SET NULL,
  attempts INTEGER NOT NULL DEFAULT 1,
  next_attempt_at TEXT,
  artifact_id TEXT
);
INSERT INTO indexing_jobs_new (id, workspace_id, source_id, status, stage, progress_current, progress_total, error_message, created_at, updated_at, kind, cancel_requested, started_by, attempts, next_attempt_at, artifact_id)
SELECT id, workspace_id, source_id, status, stage, progress_current, progress_total, error_message, created_at, updated_at, kind, cancel_requested, CASE WHEN started_by IN (SELECT id FROM users) THEN started_by END, attempts, next_attempt_at, artifact_id
FROM indexing_jobs;
DROP TABLE indexing_jobs;
ALTER TABLE indexing_jobs_new RENAME TO indexing_jobs;
CREATE INDEX idx_indexing_jobs_workspace_id ON indexing_jobs(workspace_id);
CREATE INDEX idx_indexing_jobs_status ON indexing_jobs(status);
CREATE INDEX idx_indexing_jobs_kind ON indexing_jobs(kind);
CREATE INDEX idx_indexing_jobs_workspace_status
  ON indexing_jobs(workspace_id, status);
CREATE INDEX idx_indexing_jobs_status_updated ON indexing_jobs (status, updated_at);

CREATE TABLE system_admin_promotions_new (
  email TEXT PRIMARY KEY,
  first_seen_at TEXT NOT NULL,
  user_id TEXT REFERENCES users(id) ON DELETE SET NULL,
  promoted_at TEXT
);
INSERT INTO system_admin_promotions_new (email, first_seen_at, user_id, promoted_at)
SELECT email, first_seen_at, CASE WHEN user_id IN (SELECT id FROM users) THEN user_id END, promoted_at
FROM system_admin_promotions;
DROP TABLE system_admin_promotions;
ALTER TABLE system_admin_promotions_new RENAME TO system_admin_promotions;

UPDATE agent_routines SET event_folder_id = (SELECT event_folder_id FROM routine_folders WHERE routine_folders.id = agent_routines.id)
WHERE id IN (SELECT id FROM routine_folders) AND (SELECT event_folder_id FROM routine_folders WHERE routine_folders.id = agent_routines.id) IN (SELECT id FROM folders);
DROP TABLE routine_folders;
CREATE VIEW knowledge_edges AS
  SELECT links.workspace_id AS workspace_id,
         CASE links.from_type WHEN 'memory_card' THEN 'card' WHEN 'artifact' THEN 'file' ELSE links.from_type END AS source_kind,
         links.from_id AS source_id,
         CASE links.to_type WHEN 'memory_card' THEN 'card' ELSE 'file' END AS target_kind,
         CASE WHEN links.to_type = 'chunk' THEN chunks.artifact_id ELSE links.to_id END AS target_id,
         links.relation_type AS relation,
         'stated' AS origin
  FROM links LEFT JOIN chunks ON links.to_type = 'chunk' AND chunks.id = links.to_id
  WHERE links.to_type <> 'chunk' OR chunks.artifact_id IS NOT NULL
  UNION ALL
  SELECT workspace_id, 'file', from_artifact_id, 'file', to_artifact_id, 'mentions', 'text'
  FROM artifact_mentions
  UNION ALL
  SELECT artifact_links.workspace_id, 'file', artifact_links.from_artifact_id, 'file', target.id, 'links_to', 'text'
  FROM artifact_links
  JOIN artifacts AS target ON target.workspace_id = artifact_links.workspace_id
   AND ((artifact_links.kind = 'id' AND artifact_links.target = target.id)
     OR (artifact_links.kind = 'path' AND artifact_links.target = lower(target.path))
     OR (artifact_links.kind = 'name' AND artifact_links.target IN (lower(target.title), replace(lower(target.title), '.md', ''))))
  UNION ALL
  SELECT workspace_id, 'task', task_id, CASE kind WHEN 'memory_card' THEN 'card' ELSE 'file' END, target_id, 'references', 'stated'
  FROM task_references
  UNION ALL
  SELECT workspace_id, 'project', project_id, CASE kind WHEN 'memory_card' THEN 'card' ELSE 'file' END, target_id, 'references', 'stated'
  FROM project_references
  UNION ALL
  SELECT workspace_id, 'file', artifact_id, 'file', superseded_by_artifact_id, 'superseded_by', 'stated'
  FROM artifact_lifecycle WHERE superseded_by_artifact_id IS NOT NULL
  UNION ALL
  SELECT workspace_id, 'file', id, 'folder', folder_id, 'in_folder', 'structure'
  FROM artifacts WHERE folder_id IS NOT NULL
  UNION ALL
  SELECT workspace_id, 'folder', id, 'folder', parent_id, 'in_folder', 'structure'
  FROM folders WHERE parent_id IS NOT NULL;

-- Deleting what is referenced looks for the rows that name it.
CREATE INDEX idx_folders_parent_id ON folders (parent_id);
CREATE INDEX idx_agent_upkeep_findings_artifact_id ON agent_upkeep_findings (artifact_id);
