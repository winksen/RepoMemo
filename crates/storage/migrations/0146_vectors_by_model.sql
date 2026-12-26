-- The vectors of two embedding models beside each other (V0.14.82), while a workspace changes from one to the other.
CREATE TABLE chunk_embeddings_by_model (
  chunk_id TEXT NOT NULL REFERENCES chunks(id) ON DELETE CASCADE,
  workspace_id TEXT NOT NULL REFERENCES workspaces(id) ON DELETE CASCADE,
  model TEXT NOT NULL,
  dimensions INTEGER NOT NULL,
  vector_blob BLOB NOT NULL,
  created_at TEXT NOT NULL,
  updated_at TEXT NOT NULL,
  PRIMARY KEY (chunk_id, model)
);

INSERT INTO chunk_embeddings_by_model (chunk_id, workspace_id, model, dimensions, vector_blob, created_at, updated_at)
SELECT chunk_id, workspace_id, model, dimensions, vector_blob, created_at, updated_at FROM chunk_embeddings;

DROP TABLE chunk_embeddings;
ALTER TABLE chunk_embeddings_by_model RENAME TO chunk_embeddings;
CREATE INDEX idx_chunk_embeddings_workspace_id ON chunk_embeddings(workspace_id);
