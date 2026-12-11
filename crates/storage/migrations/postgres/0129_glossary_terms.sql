-- The PostgreSQL form of migration 0129.
-- The workspace's glossary (V0.11.301): the names and terms its people use, each with a definition. A term is `proposed`
-- until a person approves it. `proposed_by` and `approved_by` are cleared when the account is anonymized or deleted.
CREATE TABLE glossary_terms (
  id TEXT PRIMARY KEY,
  workspace_id TEXT NOT NULL REFERENCES workspaces(id) ON DELETE CASCADE,
  term TEXT NOT NULL,
  synonyms_json TEXT NOT NULL DEFAULT '[]',
  definition TEXT NOT NULL DEFAULT '',
  evidence_json TEXT NOT NULL DEFAULT '[]',
  state TEXT NOT NULL DEFAULT 'proposed',
  proposed_by TEXT REFERENCES users(id) ON DELETE SET NULL,
  approved_by TEXT REFERENCES users(id) ON DELETE SET NULL,
  approved_at TEXT,
  created_at TEXT NOT NULL,
  updated_at TEXT NOT NULL
);
CREATE UNIQUE INDEX idx_glossary_terms_term ON glossary_terms (workspace_id, lower(term));
CREATE INDEX idx_glossary_terms_state ON glossary_terms (workspace_id, state);
