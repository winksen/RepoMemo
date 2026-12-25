-- The workspace a key belongs to when it is made for a whole organization (V0.13.27); only Claude's API asks for it.
ALTER TABLE cairn_connections ADD COLUMN key_workspace TEXT;
