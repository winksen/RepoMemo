-- When each file, memory card, task and project of a workspace last changed or went away, for a client that keeps a copy (V0.12.177).
-- Triggers write it, so no way of changing one can forget to. The time is the database's own, taken as the row is written.
-- A migration that makes one of these tables again has to make its triggers again too; a test in changes.rs fails otherwise.
CREATE TABLE workspace_changes (
  workspace_id TEXT NOT NULL REFERENCES workspaces(id) ON DELETE CASCADE,
  kind TEXT NOT NULL,
  item_id TEXT NOT NULL,
  changed_at TEXT NOT NULL,
  removed BIGINT NOT NULL DEFAULT 0,
  PRIMARY KEY (kind, item_id)
);
CREATE INDEX idx_workspace_changes_order ON workspace_changes (workspace_id, changed_at, kind, item_id);

INSERT INTO workspace_changes (workspace_id, kind, item_id, changed_at) SELECT workspace_id, 'file', id, updated_at FROM artifacts;
INSERT INTO workspace_changes (workspace_id, kind, item_id, changed_at) SELECT workspace_id, 'memory_card', id, updated_at FROM memory_cards;
INSERT INTO workspace_changes (workspace_id, kind, item_id, changed_at) SELECT workspace_id, 'task', id, updated_at FROM workspace_tasks;
INSERT INTO workspace_changes (workspace_id, kind, item_id, changed_at) SELECT workspace_id, 'project', id, updated_at FROM workspace_projects;

CREATE FUNCTION note_workspace_change() RETURNS trigger LANGUAGE plpgsql AS $$
BEGIN
  IF TG_OP = 'DELETE' THEN
    INSERT INTO workspace_changes (workspace_id, kind, item_id, changed_at, removed)
    SELECT OLD.workspace_id, TG_ARGV[0], OLD.id, to_char(clock_timestamp() AT TIME ZONE 'UTC', 'YYYY-MM-DD"T"HH24:MI:SS.US"Z"'), 1 WHERE EXISTS (SELECT 1 FROM workspaces WHERE id = OLD.workspace_id)
    ON CONFLICT (kind, item_id) DO UPDATE SET changed_at = excluded.changed_at, removed = excluded.removed;
  ELSE
    INSERT INTO workspace_changes (workspace_id, kind, item_id, changed_at, removed)
    VALUES (NEW.workspace_id, TG_ARGV[0], NEW.id, to_char(clock_timestamp() AT TIME ZONE 'UTC', 'YYYY-MM-DD"T"HH24:MI:SS.US"Z"'), 0)
    ON CONFLICT (kind, item_id) DO UPDATE SET changed_at = excluded.changed_at, removed = excluded.removed;
  END IF;
  RETURN NULL;
END;
$$;
CREATE TRIGGER changes_artifacts AFTER INSERT OR UPDATE OF title, path, content_hash, type, language, folder_id OR DELETE ON artifacts FOR EACH ROW EXECUTE FUNCTION note_workspace_change('file');
CREATE TRIGGER changes_memory_cards AFTER INSERT OR UPDATE OF title, body_markdown, source, confidence OR DELETE ON memory_cards FOR EACH ROW EXECUTE FUNCTION note_workspace_change('memory_card');
CREATE TRIGGER changes_workspace_tasks AFTER INSERT OR UPDATE OR DELETE ON workspace_tasks FOR EACH ROW EXECUTE FUNCTION note_workspace_change('task');
CREATE TRIGGER changes_workspace_projects AFTER INSERT OR UPDATE OR DELETE ON workspace_projects FOR EACH ROW EXECUTE FUNCTION note_workspace_change('project');

-- The files of a connector that is held back go away for readers, and come back when it is released.
CREATE FUNCTION note_quarantine_change() RETURNS trigger LANGUAGE plpgsql AS $$
BEGIN
  UPDATE workspace_changes SET changed_at = to_char(clock_timestamp() AT TIME ZONE 'UTC', 'YYYY-MM-DD"T"HH24:MI:SS.US"Z"'), removed = CASE WHEN TG_OP = 'DELETE' THEN 0 ELSE 1 END
  WHERE kind = 'file' AND item_id IN (
    SELECT id FROM artifacts WHERE source_id = CASE WHEN TG_OP = 'DELETE' THEN OLD.source_id ELSE NEW.source_id END);
  RETURN NULL;
END;
$$;
CREATE TRIGGER changes_quarantine AFTER INSERT OR DELETE ON connector_quarantine FOR EACH ROW EXECUTE FUNCTION note_quarantine_change();
