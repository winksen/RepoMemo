-- Names to search by (V0.11.286): titles, paths and symbol names, read three letters at a time, so part of a name or a
-- misspelt one is still found. The rows are kept by triggers on the tables the names come from.
CREATE TABLE search_names (
  id INTEGER PRIMARY KEY,
  workspace_id TEXT NOT NULL,
  artifact_id TEXT NOT NULL,
  symbol_id TEXT,
  name TEXT NOT NULL
);
CREATE INDEX idx_search_names_artifact ON search_names(artifact_id);
CREATE INDEX idx_search_names_symbol ON search_names(symbol_id) WHERE symbol_id IS NOT NULL;

CREATE VIRTUAL TABLE search_names_fts USING fts5(name, content='search_names', content_rowid='id', tokenize='trigram');

CREATE TRIGGER search_names_ai AFTER INSERT ON search_names BEGIN
  INSERT INTO search_names_fts(rowid, name) VALUES (new.id, new.name);
END;

CREATE TRIGGER search_names_ad AFTER DELETE ON search_names BEGIN
  INSERT INTO search_names_fts(search_names_fts, rowid, name) VALUES ('delete', old.id, old.name);
END;

CREATE TRIGGER artifacts_names_ai AFTER INSERT ON artifacts BEGIN
  INSERT INTO search_names(workspace_id, artifact_id, name) VALUES (new.workspace_id, new.id, new.title);
  INSERT INTO search_names(workspace_id, artifact_id, name)
  SELECT new.workspace_id, new.id, new.path WHERE new.path <> new.title;
END;

CREATE TRIGGER artifacts_names_au AFTER UPDATE OF title, path ON artifacts
WHEN old.title <> new.title OR old.path <> new.path BEGIN
  DELETE FROM search_names WHERE artifact_id = old.id AND symbol_id IS NULL;
  INSERT INTO search_names(workspace_id, artifact_id, name) VALUES (new.workspace_id, new.id, new.title);
  INSERT INTO search_names(workspace_id, artifact_id, name)
  SELECT new.workspace_id, new.id, new.path WHERE new.path <> new.title;
END;

CREATE TRIGGER artifacts_names_ad AFTER DELETE ON artifacts BEGIN
  DELETE FROM search_names WHERE artifact_id = old.id;
END;

CREATE TRIGGER symbols_names_ai AFTER INSERT ON symbols BEGIN
  INSERT INTO search_names(workspace_id, artifact_id, symbol_id, name)
  VALUES (new.workspace_id, new.artifact_id, new.id, new.name);
END;

CREATE TRIGGER symbols_names_ad AFTER DELETE ON symbols BEGIN
  DELETE FROM search_names WHERE symbol_id = old.id;
END;

INSERT INTO search_names(workspace_id, artifact_id, name) SELECT workspace_id, id, title FROM artifacts;
INSERT INTO search_names(workspace_id, artifact_id, name) SELECT workspace_id, id, path FROM artifacts WHERE path <> title;
INSERT INTO search_names(workspace_id, artifact_id, symbol_id, name) SELECT workspace_id, artifact_id, id, name FROM symbols;
