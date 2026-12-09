-- The PostgreSQL form of migration 0117. A routine keeps the limit of the token that made it (V0.11.237, audit SA-19). A routine runs later, on its own, as its owner; when a
-- token limited to chosen workspaces created it, the run reaches only those workspaces (the organization's knowledge workspace
-- included), as the token did. Null means the routine was made by a session or an unlimited token. A JSON array of workspace ids.
ALTER TABLE agent_routines ADD COLUMN token_workspaces_json TEXT;
