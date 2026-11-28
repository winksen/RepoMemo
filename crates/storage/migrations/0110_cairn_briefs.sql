-- CAIRN's brief of a workspace (V0.9.153): what CAIRN learned about a workspace before it answers there, written by a background job in
-- sections and signed off by an administrator. A workspace has at most one approved brief (the one in force), older ones kept as
-- superseded, and at most one draft being prepared or waiting for review; failed and rejected drafts stay until the next one. Sections are
-- rows so each can be edited, removed or, later, searched. The brief is not in workspace archives: a restored workspace prepares a new one.
CREATE TABLE cairn_briefs (
  id TEXT PRIMARY KEY,
  workspace_id TEXT NOT NULL REFERENCES workspaces(id) ON DELETE CASCADE,
  version INTEGER NOT NULL,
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

-- The two guards: one brief in force, and one draft in progress, for each workspace.
CREATE UNIQUE INDEX cairn_briefs_one_approved ON cairn_briefs (workspace_id) WHERE state = 'approved';
CREATE UNIQUE INDEX cairn_briefs_one_open_draft ON cairn_briefs (workspace_id) WHERE state IN ('preparing', 'ready');

CREATE TABLE cairn_brief_sections (
  brief_id TEXT NOT NULL REFERENCES cairn_briefs(id) ON DELETE CASCADE,
  key TEXT NOT NULL,
  position INTEGER NOT NULL,
  title TEXT NOT NULL,
  body TEXT NOT NULL,
  sources_json TEXT NOT NULL DEFAULT '[]',
  edited INTEGER NOT NULL DEFAULT 0,
  PRIMARY KEY (brief_id, key)
);
