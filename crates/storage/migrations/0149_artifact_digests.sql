-- What a file says in a few sentences, with its key terms and the questions it answers (V0.14.109). It is made once for a
-- content: an empty one says that the model could not, and is not asked again. The lists are JSON.
CREATE TABLE artifact_digests (
  artifact_id TEXT PRIMARY KEY REFERENCES artifacts(id) ON DELETE CASCADE,
  content_hash TEXT NOT NULL,
  summary TEXT NOT NULL,
  key_terms TEXT NOT NULL,
  questions TEXT NOT NULL,
  model TEXT NOT NULL,
  made_at TEXT NOT NULL
);
