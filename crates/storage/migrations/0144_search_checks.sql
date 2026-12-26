-- A question a workspace expects to find a file with (V0.14.7), and the place that file had when the questions were last run:
-- none while it has not been run, 0 when the file was not in the results.
CREATE TABLE search_checks (
  id TEXT PRIMARY KEY,
  workspace_id TEXT NOT NULL REFERENCES workspaces(id) ON DELETE CASCADE,
  artifact_id TEXT NOT NULL REFERENCES artifacts(id) ON DELETE CASCADE,
  query TEXT NOT NULL,
  place BIGINT,
  checked_at TEXT,
  created_at TEXT NOT NULL
);

CREATE INDEX idx_search_checks_workspace ON search_checks (workspace_id, created_at);
CREATE INDEX idx_search_checks_artifact ON search_checks (artifact_id);
