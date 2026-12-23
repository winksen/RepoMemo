-- Names to search by (V0.12.90): the titles, paths and symbol names SQLite keeps in a table of its own (migration 0123). Here a
-- view reads them where they are, through indexes on their runs of three letters.
SELECT pg_advisory_xact_lock(7236061312);
CREATE EXTENSION IF NOT EXISTS pg_trgm SCHEMA public;

CREATE VIEW search_names AS
  SELECT workspace_id, id AS artifact_id, NULL::TEXT AS symbol_id, title AS name FROM artifacts
  UNION ALL
  SELECT workspace_id, id, NULL::TEXT, path FROM artifacts WHERE path <> title
  UNION ALL
  SELECT workspace_id, artifact_id, id, name FROM symbols;

CREATE INDEX idx_artifacts_title_letters ON artifacts USING GIN (title public.gin_trgm_ops);
CREATE INDEX idx_artifacts_path_letters ON artifacts USING GIN (path public.gin_trgm_ops);
CREATE INDEX idx_symbols_name_letters ON symbols USING GIN (name public.gin_trgm_ops);
