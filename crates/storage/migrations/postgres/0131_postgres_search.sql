-- Keyword search on PostgreSQL (V0.12.87): the words of each passage, its heading (weight A), the title, path, folders and
-- kind of its file (B) and its text (D), kept by the database itself. SQLite does the same with FTS5.
CREATE TEXT SEARCH CONFIGURATION repomemo (COPY = pg_catalog.simple);

-- Punctuation as spaces, so `user.service` and `docs/api-guide.md` are read as their words and not as a host or a path.
CREATE FUNCTION repomemo_spaced(said TEXT) RETURNS TEXT LANGUAGE sql IMMUTABLE PARALLEL SAFE AS $$
  SELECT translate(COALESCE(said, ''), '!"#$%&''()*+,-./:;<=>?@[\]^_`{|}~', repeat(' ', 32))
$$;

ALTER TABLE chunks ADD COLUMN words TSVECTOR GENERATED ALWAYS AS (
  setweight(to_tsvector('repomemo', repomemo_spaced(heading_path)), 'A')
  || setweight(to_tsvector('repomemo', repomemo_spaced(context)), 'B')
  || to_tsvector('repomemo', repomemo_spaced(text))
) STORED;
CREATE INDEX idx_chunks_words ON chunks USING GIN (words);
