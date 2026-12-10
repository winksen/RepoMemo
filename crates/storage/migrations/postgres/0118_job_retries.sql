-- The PostgreSQL form of migration 0118.
-- Jobs that retry (V0.11.246). A job says which try it is and, when it failed for a passing reason (the network, a busy
-- provider, a full disk), when it is tried again. `artifact_id` names the one file a job indexes, so an administrator can run
-- a failed one again.
ALTER TABLE indexing_jobs ADD COLUMN attempts BIGINT NOT NULL DEFAULT 1;
ALTER TABLE indexing_jobs ADD COLUMN next_attempt_at TEXT;
ALTER TABLE indexing_jobs ADD COLUMN artifact_id TEXT;
