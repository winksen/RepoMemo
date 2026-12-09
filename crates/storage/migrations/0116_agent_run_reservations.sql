-- CAIRN runs that have started and not finished (V0.11.235, audit SA-18). A run is written to agent_runs only when its answer
-- exists, so until then its tokens were invisible to the budgets and nothing stopped one person starting many. A reservation is a
-- row from the moment the model is about to be called to the moment the run is stored (or the request is dropped); the budgets
-- count it, and a person has at most one. It is server state, never archived.
CREATE TABLE IF NOT EXISTS agent_run_reservations (
  id TEXT PRIMARY KEY,
  user_id TEXT NOT NULL REFERENCES users(id) ON DELETE CASCADE,
  workspace_id TEXT NOT NULL REFERENCES workspaces(id) ON DELETE CASCADE,
  tokens INTEGER NOT NULL,
  started_at TEXT NOT NULL
);
CREATE INDEX IF NOT EXISTS idx_agent_run_reservations_user ON agent_run_reservations(user_id);
CREATE INDEX IF NOT EXISTS idx_agent_run_reservations_workspace ON agent_run_reservations(workspace_id);
