-- A file or a memory card that administrators put first for a search (V0.14.99), and how often it was opened from there.
-- `query` is in lower case, with one space between words.
CREATE TABLE search_pins (
  id TEXT PRIMARY KEY,
  workspace_id TEXT NOT NULL REFERENCES workspaces(id) ON DELETE CASCADE,
  artifact_id TEXT REFERENCES artifacts(id) ON DELETE CASCADE,
  memory_card_id TEXT REFERENCES memory_cards(id) ON DELETE CASCADE,
  query TEXT NOT NULL,
  opened BIGINT NOT NULL DEFAULT 0,
  created_at TEXT NOT NULL,
  CHECK ((artifact_id IS NULL) <> (memory_card_id IS NULL))
);

CREATE INDEX idx_search_pins_query ON search_pins (workspace_id, query);
CREATE INDEX idx_search_pins_artifact ON search_pins (artifact_id);
CREATE INDEX idx_search_pins_card ON search_pins (memory_card_id);
