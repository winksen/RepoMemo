-- System administrators named by address (V0.11.121, audit SA-2). REPOMEMO_SYSTEM_ADMIN_EMAILS promotes an account once:
-- the first start that sees an address records it here, and only an account that existed and was verified before that
-- moment is promoted. An address registered later, or an account that was already promoted and then demoted, is not
-- promoted again. This is server state: the workspace archive does not carry it, and anonymizing a person clears `user_id`.
CREATE TABLE IF NOT EXISTS system_admin_promotions (
  email TEXT PRIMARY KEY,
  first_seen_at TEXT NOT NULL,
  user_id TEXT,
  promoted_at TEXT
);
