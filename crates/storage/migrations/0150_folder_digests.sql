-- What a folder holds, written from the digests of its own files (V0.14.111). `made_of` tells which: another set makes it again.
CREATE TABLE folder_digests (
  folder_id TEXT PRIMARY KEY REFERENCES folders(id) ON DELETE CASCADE,
  made_of TEXT NOT NULL,
  summary TEXT NOT NULL,
  model TEXT NOT NULL,
  made_at TEXT NOT NULL
);
