-- What people searched for on the search page (V0.14.124): their recent and frequent searches, and what finds nothing.
-- `query` has one space between words. Rows older than 90 days are dropped.
CREATE TABLE search_log (
  id TEXT PRIMARY KEY,
  workspace_id TEXT NOT NULL REFERENCES workspaces(id) ON DELETE CASCADE,
  user_id TEXT NOT NULL REFERENCES users(id) ON DELETE CASCADE,
  query TEXT NOT NULL,
  results BIGINT NOT NULL,
  created_at TEXT NOT NULL
);

CREATE INDEX idx_search_log_person ON search_log (workspace_id, user_id, created_at);
CREATE INDEX idx_search_log_day ON search_log (workspace_id, created_at);
CREATE INDEX idx_search_log_user ON search_log (user_id);
