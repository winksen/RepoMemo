-- The PostgreSQL form of migration 0127.
-- Vectors of memory cards (V0.11.291), so a card is found by what it means and not only by its words. Made by the
-- workspace's embedding provider, and made again when the card changes.
CREATE TABLE memory_card_embeddings (
  card_id TEXT PRIMARY KEY REFERENCES memory_cards(id) ON DELETE CASCADE,
  workspace_id TEXT NOT NULL REFERENCES workspaces(id) ON DELETE CASCADE,
  model TEXT NOT NULL,
  -- the card's updated_at when it was embedded
  card_updated_at TEXT NOT NULL,
  vector_blob BYTEA NOT NULL
);
CREATE INDEX idx_memory_card_embeddings_workspace ON memory_card_embeddings (workspace_id, model);
