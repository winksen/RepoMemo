-- Accents in keyword search (V0.12.89): `resume` finds `résumé`, as FTS5's `remove_diacritics` does. The words of the passages
-- are read again with it.
-- Two servers' schemas in one database may install the extension at the same moment, which PostgreSQL refuses.
SELECT pg_advisory_xact_lock(7236061312);
CREATE EXTENSION IF NOT EXISTS unaccent SCHEMA public;
ALTER TEXT SEARCH CONFIGURATION repomemo
  ALTER MAPPING FOR hword, hword_part, word, numword, numhword WITH public.unaccent, pg_catalog.simple;

ALTER TABLE chunks DROP COLUMN words;
ALTER TABLE chunks ADD COLUMN words TSVECTOR GENERATED ALWAYS AS (
  setweight(to_tsvector('repomemo', repomemo_spaced(heading_path)), 'A')
  || setweight(to_tsvector('repomemo', repomemo_spaced(context)), 'B')
  || to_tsvector('repomemo', repomemo_spaced(text))
) STORED;
CREATE INDEX idx_chunks_words ON chunks USING GIN (words);
