-- The PostgreSQL form of migration 0121.
-- A file's kind (V0.11.282): the rule that gave it, or the person who chose it, whom no rule overrides.
ALTER TABLE artifacts ADD COLUMN kind_rule TEXT;
ALTER TABLE artifacts ADD COLUMN kind_set_by TEXT;
