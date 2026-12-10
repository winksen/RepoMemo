-- Titles, paths and kinds in keyword search (V0.11.284). Each passage gains a `context`: the words of its file's title,
-- path, folders and kind. The index is built again with it, and reads accented words without their accents, as the chat
-- index does. The context of existing passages is written when their files are indexed again.
ALTER TABLE chunks ADD COLUMN context TEXT;

DROP TRIGGER IF EXISTS chunks_ai;
DROP TRIGGER IF EXISTS chunks_ad;
DROP TRIGGER IF EXISTS chunks_au;
DROP TABLE IF EXISTS chunks_fts;

CREATE VIRTUAL TABLE chunks_fts USING fts5(
  text,
  heading_path,
  context,
  artifact_id UNINDEXED,
  workspace_id UNINDEXED,
  content='chunks',
  content_rowid='rowid',
  tokenize='unicode61 remove_diacritics 2'
);

CREATE TRIGGER chunks_ai AFTER INSERT ON chunks BEGIN
  INSERT INTO chunks_fts(rowid, text, heading_path, context, artifact_id, workspace_id)
  VALUES (new.rowid, new.text, new.heading_path, new.context, new.artifact_id, new.workspace_id);
END;

CREATE TRIGGER chunks_ad AFTER DELETE ON chunks BEGIN
  INSERT INTO chunks_fts(chunks_fts, rowid, text, heading_path, context, artifact_id, workspace_id)
  VALUES('delete', old.rowid, old.text, old.heading_path, old.context, old.artifact_id, old.workspace_id);
END;

CREATE TRIGGER chunks_au AFTER UPDATE ON chunks BEGIN
  INSERT INTO chunks_fts(chunks_fts, rowid, text, heading_path, context, artifact_id, workspace_id)
  VALUES('delete', old.rowid, old.text, old.heading_path, old.context, old.artifact_id, old.workspace_id);
  INSERT INTO chunks_fts(rowid, text, heading_path, context, artifact_id, workspace_id)
  VALUES (new.rowid, new.text, new.heading_path, new.context, new.artifact_id, new.workspace_id);
END;

INSERT INTO chunks_fts(chunks_fts) VALUES('rebuild');
