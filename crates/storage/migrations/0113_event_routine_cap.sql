-- A daily cap on event routines (V0.11.42): the UTC day the runs are counted for, how many there were, and the day the
-- routine's chat was told that the cap was reached.
ALTER TABLE agent_routines ADD COLUMN event_runs_day TEXT;
ALTER TABLE agent_routines ADD COLUMN event_runs INTEGER NOT NULL DEFAULT 0;
ALTER TABLE agent_routines ADD COLUMN event_capped_day TEXT;
