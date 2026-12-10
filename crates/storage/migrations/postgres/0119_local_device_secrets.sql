-- The PostgreSQL form of migration 0119.
-- The personal edition's device sign-in (V0.11.253). The desktop app keeps a long random secret in the system's credential
-- store and the server keeps only its SHA-256, for the owner. A team server never writes here.
CREATE TABLE local_device_secrets (
  user_id TEXT PRIMARY KEY REFERENCES users(id) ON DELETE CASCADE,
  secret_hash TEXT NOT NULL,
  created_at TEXT NOT NULL
);
