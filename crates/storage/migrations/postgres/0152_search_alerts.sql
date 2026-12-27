-- Saved searches someone asked to be told about (V0.14.125). `checked_at` is the last pass: what changed since is new.
CREATE TABLE search_alerts (
  search_id TEXT NOT NULL REFERENCES workspace_saved_searches(id) ON DELETE CASCADE,
  user_id TEXT NOT NULL REFERENCES users(id) ON DELETE CASCADE,
  checked_at TEXT NOT NULL,
  PRIMARY KEY (search_id, user_id)
);

CREATE INDEX idx_search_alerts_user ON search_alerts (user_id);
CREATE INDEX idx_search_alerts_checked ON search_alerts (checked_at);
