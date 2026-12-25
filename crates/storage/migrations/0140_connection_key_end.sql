-- The day a connection's key ends (V0.13.67), as YYYY-MM-DD, so that somebody is reminded before it does.
ALTER TABLE cairn_connections ADD COLUMN key_ends_on TEXT;
