-- The references between tables that no constraint declared (V0.12.124). What pointed at something gone is cleaned first: a row
-- that means nothing without it goes, and an optional reference is emptied. The id columns that still have no constraint are
-- listed with their reason in `every_id_column_has_a_constraint_or_a_reason`.

DELETE FROM folders WHERE workspace_id NOT IN (SELECT id FROM workspaces);
UPDATE folders SET parent_id = NULL WHERE parent_id NOT IN (SELECT id FROM folders);
UPDATE folders SET created_by = NULL WHERE created_by NOT IN (SELECT id FROM users);
ALTER TABLE folders
  ADD FOREIGN KEY (workspace_id) REFERENCES workspaces(id) ON DELETE CASCADE,
  ADD FOREIGN KEY (parent_id) REFERENCES folders(id) ON DELETE CASCADE,
  ADD FOREIGN KEY (created_by) REFERENCES users(id) ON DELETE SET NULL;

DELETE FROM refresh_tokens WHERE user_id NOT IN (SELECT id FROM users);
ALTER TABLE refresh_tokens
  ADD FOREIGN KEY (user_id) REFERENCES users(id) ON DELETE CASCADE;

DELETE FROM artifact_index_failures WHERE artifact_id NOT IN (SELECT id FROM artifacts);
ALTER TABLE artifact_index_failures
  ADD FOREIGN KEY (artifact_id) REFERENCES artifacts(id) ON DELETE CASCADE;

UPDATE agent_upkeep_findings SET artifact_id = NULL WHERE artifact_id NOT IN (SELECT id FROM artifacts);
ALTER TABLE agent_upkeep_findings
  ADD FOREIGN KEY (artifact_id) REFERENCES artifacts(id) ON DELETE SET NULL;

UPDATE indexing_jobs SET started_by = NULL WHERE started_by NOT IN (SELECT id FROM users);
ALTER TABLE indexing_jobs
  ADD FOREIGN KEY (started_by) REFERENCES users(id) ON DELETE SET NULL;

UPDATE system_admin_promotions SET user_id = NULL WHERE user_id NOT IN (SELECT id FROM users);
ALTER TABLE system_admin_promotions
  ADD FOREIGN KEY (user_id) REFERENCES users(id) ON DELETE SET NULL;

-- Deleting what is referenced looks for the rows that name it.
CREATE INDEX idx_folders_parent_id ON folders (parent_id);
CREATE INDEX idx_agent_upkeep_findings_artifact_id ON agent_upkeep_findings (artifact_id);
