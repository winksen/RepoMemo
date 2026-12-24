-- The first answer of a request sent with an `Idempotency-Key`, kept for a day so that a repeat gets it again (V0.12.160). The key is
-- kept as a hash with whose it is; `status` is empty while the first request still runs.
CREATE TABLE idempotency_keys (
  key_hash TEXT PRIMARY KEY,
  user_id TEXT NOT NULL REFERENCES users(id) ON DELETE CASCADE,
  request_hash TEXT NOT NULL,
  status INTEGER,
  answer TEXT NOT NULL DEFAULT '',
  created_at TEXT NOT NULL
);
CREATE INDEX idx_idempotency_keys_created ON idempotency_keys (created_at);
CREATE INDEX idx_idempotency_keys_user ON idempotency_keys (user_id);
