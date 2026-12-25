-- What a run sent to its model last (V0.13.69), after masking, for the person who asked. It goes with the run.
CREATE TABLE agent_run_sent (
  run_id TEXT PRIMARY KEY NOT NULL REFERENCES agent_runs(id) ON DELETE CASCADE,
  messages_json TEXT NOT NULL
);
