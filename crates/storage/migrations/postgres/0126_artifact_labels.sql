-- The PostgreSQL form of migration 0126.
-- Labels on files (V0.11.290): the workspace's labels, put on evidence as well as tasks. A table of its own beside the
-- task links, so those and their queries do not change.
CREATE TABLE artifact_labels (
  artifact_id TEXT NOT NULL REFERENCES artifacts(id) ON DELETE CASCADE,
  label_id TEXT NOT NULL REFERENCES task_labels(id) ON DELETE CASCADE,
  created_at TEXT NOT NULL,
  PRIMARY KEY (artifact_id, label_id)
);
CREATE INDEX idx_artifact_labels_label ON artifact_labels (label_id);
