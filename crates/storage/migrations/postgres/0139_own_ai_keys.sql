-- A person's own key for a connection of the model catalog (V0.13.66), sealed; only their own questions are asked with it.
CREATE TABLE own_ai_keys (
  user_id TEXT NOT NULL REFERENCES users(id) ON DELETE CASCADE,
  connection_id TEXT NOT NULL REFERENCES cairn_connections(id) ON DELETE CASCADE,
  api_key_sealed TEXT NOT NULL,
  created_at TEXT NOT NULL,
  PRIMARY KEY (user_id, connection_id)
);
CREATE INDEX idx_own_ai_keys_connection ON own_ai_keys (connection_id);
