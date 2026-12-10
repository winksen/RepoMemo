-- The PostgreSQL form of migration 0125.
-- The links written in a document (V0.11.288). A link is kept as it was written and matched to a file when it is read,
-- so a link to a file added later works, and one that matches nothing can be told.
CREATE TABLE artifact_links (
  workspace_id TEXT NOT NULL REFERENCES workspaces(id) ON DELETE CASCADE,
  from_artifact_id TEXT NOT NULL REFERENCES artifacts(id) ON DELETE CASCADE,
  -- 'path': a file path, resolved against the linking file's folder; 'name': a [[wiki]] link; 'id': an app address
  kind TEXT NOT NULL,
  target TEXT NOT NULL,
  PRIMARY KEY (from_artifact_id, kind, target)
);
CREATE INDEX idx_artifact_links_target ON artifact_links (workspace_id, kind, target);
