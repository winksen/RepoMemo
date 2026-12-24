-- When each file, memory card, task and project of a workspace last changed or went away, for a client that keeps a copy (V0.12.177).
-- Triggers write it, so no way of changing one can forget to. The time is the database's own, taken as the row is written.
-- A migration that makes one of these tables again has to make its triggers again too; a test in changes.rs fails otherwise.
CREATE TABLE workspace_changes (
  workspace_id TEXT NOT NULL REFERENCES workspaces(id) ON DELETE CASCADE,
  kind TEXT NOT NULL,
  item_id TEXT NOT NULL,
  changed_at TEXT NOT NULL,
  removed INTEGER NOT NULL DEFAULT 0,
  PRIMARY KEY (kind, item_id)
);
CREATE INDEX idx_workspace_changes_order ON workspace_changes (workspace_id, changed_at, kind, item_id);

INSERT INTO workspace_changes (workspace_id, kind, item_id, changed_at) SELECT workspace_id, 'file', id, updated_at FROM artifacts;
INSERT INTO workspace_changes (workspace_id, kind, item_id, changed_at) SELECT workspace_id, 'memory_card', id, updated_at FROM memory_cards;
INSERT INTO workspace_changes (workspace_id, kind, item_id, changed_at) SELECT workspace_id, 'task', id, updated_at FROM workspace_tasks;
INSERT INTO workspace_changes (workspace_id, kind, item_id, changed_at) SELECT workspace_id, 'project', id, updated_at FROM workspace_projects;

CREATE TRIGGER changes_artifacts_ai AFTER INSERT ON artifacts BEGIN
  INSERT INTO workspace_changes (workspace_id, kind, item_id, changed_at, removed) VALUES (NEW.workspace_id, 'file', NEW.id, strftime('%Y-%m-%dT%H:%M:%fZ', 'now'), 0)
  ON CONFLICT (kind, item_id) DO UPDATE SET changed_at = excluded.changed_at, removed = excluded.removed;
END;

CREATE TRIGGER changes_artifacts_au AFTER UPDATE OF title, path, content_hash, type, language, folder_id ON artifacts BEGIN
  INSERT INTO workspace_changes (workspace_id, kind, item_id, changed_at, removed) VALUES (NEW.workspace_id, 'file', NEW.id, strftime('%Y-%m-%dT%H:%M:%fZ', 'now'), 0)
  ON CONFLICT (kind, item_id) DO UPDATE SET changed_at = excluded.changed_at, removed = excluded.removed;
END;

CREATE TRIGGER changes_artifacts_ad AFTER DELETE ON artifacts WHEN EXISTS (SELECT 1 FROM workspaces WHERE id = OLD.workspace_id) BEGIN
  INSERT INTO workspace_changes (workspace_id, kind, item_id, changed_at, removed) VALUES (OLD.workspace_id, 'file', OLD.id, strftime('%Y-%m-%dT%H:%M:%fZ', 'now'), 1)
  ON CONFLICT (kind, item_id) DO UPDATE SET changed_at = excluded.changed_at, removed = excluded.removed;
END;

CREATE TRIGGER changes_memory_cards_ai AFTER INSERT ON memory_cards BEGIN
  INSERT INTO workspace_changes (workspace_id, kind, item_id, changed_at, removed) VALUES (NEW.workspace_id, 'memory_card', NEW.id, strftime('%Y-%m-%dT%H:%M:%fZ', 'now'), 0)
  ON CONFLICT (kind, item_id) DO UPDATE SET changed_at = excluded.changed_at, removed = excluded.removed;
END;

CREATE TRIGGER changes_memory_cards_au AFTER UPDATE OF title, body_markdown, source, confidence ON memory_cards BEGIN
  INSERT INTO workspace_changes (workspace_id, kind, item_id, changed_at, removed) VALUES (NEW.workspace_id, 'memory_card', NEW.id, strftime('%Y-%m-%dT%H:%M:%fZ', 'now'), 0)
  ON CONFLICT (kind, item_id) DO UPDATE SET changed_at = excluded.changed_at, removed = excluded.removed;
END;

CREATE TRIGGER changes_memory_cards_ad AFTER DELETE ON memory_cards WHEN EXISTS (SELECT 1 FROM workspaces WHERE id = OLD.workspace_id) BEGIN
  INSERT INTO workspace_changes (workspace_id, kind, item_id, changed_at, removed) VALUES (OLD.workspace_id, 'memory_card', OLD.id, strftime('%Y-%m-%dT%H:%M:%fZ', 'now'), 1)
  ON CONFLICT (kind, item_id) DO UPDATE SET changed_at = excluded.changed_at, removed = excluded.removed;
END;

CREATE TRIGGER changes_workspace_tasks_ai AFTER INSERT ON workspace_tasks BEGIN
  INSERT INTO workspace_changes (workspace_id, kind, item_id, changed_at, removed) VALUES (NEW.workspace_id, 'task', NEW.id, strftime('%Y-%m-%dT%H:%M:%fZ', 'now'), 0)
  ON CONFLICT (kind, item_id) DO UPDATE SET changed_at = excluded.changed_at, removed = excluded.removed;
END;

CREATE TRIGGER changes_workspace_tasks_au AFTER UPDATE ON workspace_tasks BEGIN
  INSERT INTO workspace_changes (workspace_id, kind, item_id, changed_at, removed) VALUES (NEW.workspace_id, 'task', NEW.id, strftime('%Y-%m-%dT%H:%M:%fZ', 'now'), 0)
  ON CONFLICT (kind, item_id) DO UPDATE SET changed_at = excluded.changed_at, removed = excluded.removed;
END;

CREATE TRIGGER changes_workspace_tasks_ad AFTER DELETE ON workspace_tasks WHEN EXISTS (SELECT 1 FROM workspaces WHERE id = OLD.workspace_id) BEGIN
  INSERT INTO workspace_changes (workspace_id, kind, item_id, changed_at, removed) VALUES (OLD.workspace_id, 'task', OLD.id, strftime('%Y-%m-%dT%H:%M:%fZ', 'now'), 1)
  ON CONFLICT (kind, item_id) DO UPDATE SET changed_at = excluded.changed_at, removed = excluded.removed;
END;

CREATE TRIGGER changes_workspace_projects_ai AFTER INSERT ON workspace_projects BEGIN
  INSERT INTO workspace_changes (workspace_id, kind, item_id, changed_at, removed) VALUES (NEW.workspace_id, 'project', NEW.id, strftime('%Y-%m-%dT%H:%M:%fZ', 'now'), 0)
  ON CONFLICT (kind, item_id) DO UPDATE SET changed_at = excluded.changed_at, removed = excluded.removed;
END;

CREATE TRIGGER changes_workspace_projects_au AFTER UPDATE ON workspace_projects BEGIN
  INSERT INTO workspace_changes (workspace_id, kind, item_id, changed_at, removed) VALUES (NEW.workspace_id, 'project', NEW.id, strftime('%Y-%m-%dT%H:%M:%fZ', 'now'), 0)
  ON CONFLICT (kind, item_id) DO UPDATE SET changed_at = excluded.changed_at, removed = excluded.removed;
END;

CREATE TRIGGER changes_workspace_projects_ad AFTER DELETE ON workspace_projects WHEN EXISTS (SELECT 1 FROM workspaces WHERE id = OLD.workspace_id) BEGIN
  INSERT INTO workspace_changes (workspace_id, kind, item_id, changed_at, removed) VALUES (OLD.workspace_id, 'project', OLD.id, strftime('%Y-%m-%dT%H:%M:%fZ', 'now'), 1)
  ON CONFLICT (kind, item_id) DO UPDATE SET changed_at = excluded.changed_at, removed = excluded.removed;
END;

-- The files of a connector that is held back go away for readers, and come back when it is released.
CREATE TRIGGER changes_quarantine_ai AFTER INSERT ON connector_quarantine BEGIN
  UPDATE workspace_changes SET changed_at = strftime('%Y-%m-%dT%H:%M:%fZ', 'now'), removed = 1
  WHERE kind = 'file' AND item_id IN (SELECT id FROM artifacts WHERE source_id = NEW.source_id);
END;

CREATE TRIGGER changes_quarantine_ad AFTER DELETE ON connector_quarantine BEGIN
  UPDATE workspace_changes SET changed_at = strftime('%Y-%m-%dT%H:%M:%fZ', 'now'), removed = 0
  WHERE kind = 'file' AND item_id IN (SELECT id FROM artifacts WHERE source_id = OLD.source_id);
END;
