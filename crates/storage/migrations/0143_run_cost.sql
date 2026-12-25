-- What a run cost (V0.13.78), in millionths of a US dollar, by the prices of its day. None is unknown; 0 is a model of one's own.
ALTER TABLE agent_runs ADD COLUMN cost_micros BIGINT;
