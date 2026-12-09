-- The PostgreSQL form of migration 0116 (V0.11.235): CAIRN runs that have started and not finished.
CREATE TABLE IF NOT EXISTS agent_run_reservations (
  id TEXT PRIMARY KEY,
  user_id TEXT NOT NULL REFERENCES users(id) ON DELETE CASCADE,
  workspace_id TEXT NOT NULL REFERENCES workspaces(id) ON DELETE CASCADE,
  tokens BIGINT NOT NULL,
  started_at TEXT NOT NULL
);
CREATE INDEX IF NOT EXISTS idx_agent_run_reservations_user ON agent_run_reservations(user_id);
CREATE INDEX IF NOT EXISTS idx_agent_run_reservations_workspace ON agent_run_reservations(workspace_id);
