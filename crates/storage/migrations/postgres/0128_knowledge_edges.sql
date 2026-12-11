-- The PostgreSQL form of migration 0128.
-- One model for how things relate (V0.11.292): every relation the product stores, read as rows of
-- (source, target, relation, origin). The kinds are file, card, task, project and folder. `origin` says how the relation
-- came to be: `stated` (a person or the product wrote it down), `text` (read from a document's words) or `structure`
-- (where a file lives). Similarity by meaning is not stored, so it is not here; it joins in code.
CREATE VIEW knowledge_edges AS
  SELECT links.workspace_id AS workspace_id,
         CASE links.from_type WHEN 'memory_card' THEN 'card' WHEN 'artifact' THEN 'file' ELSE links.from_type END AS source_kind,
         links.from_id AS source_id,
         CASE links.to_type WHEN 'memory_card' THEN 'card' ELSE 'file' END AS target_kind,
         CASE WHEN links.to_type = 'chunk' THEN chunks.artifact_id ELSE links.to_id END AS target_id,
         links.relation_type AS relation,
         'stated' AS origin
  FROM links LEFT JOIN chunks ON links.to_type = 'chunk' AND chunks.id = links.to_id
  WHERE links.to_type <> 'chunk' OR chunks.artifact_id IS NOT NULL
  UNION ALL
  SELECT workspace_id, 'file', from_artifact_id, 'file', to_artifact_id, 'mentions', 'text'
  FROM artifact_mentions
  UNION ALL
  SELECT artifact_links.workspace_id, 'file', artifact_links.from_artifact_id, 'file', target.id, 'links_to', 'text'
  FROM artifact_links
  JOIN artifacts AS target ON target.workspace_id = artifact_links.workspace_id
   AND ((artifact_links.kind = 'id' AND artifact_links.target = target.id)
     OR (artifact_links.kind = 'path' AND artifact_links.target = lower(target.path))
     OR (artifact_links.kind = 'name' AND artifact_links.target IN (lower(target.title), replace(lower(target.title), '.md', ''))))
  UNION ALL
  SELECT workspace_id, 'task', task_id, CASE kind WHEN 'memory_card' THEN 'card' ELSE 'file' END, target_id, 'references', 'stated'
  FROM task_references
  UNION ALL
  SELECT workspace_id, 'project', project_id, CASE kind WHEN 'memory_card' THEN 'card' ELSE 'file' END, target_id, 'references', 'stated'
  FROM project_references
  UNION ALL
  SELECT workspace_id, 'file', artifact_id, 'file', superseded_by_artifact_id, 'superseded_by', 'stated'
  FROM artifact_lifecycle WHERE superseded_by_artifact_id IS NOT NULL
  UNION ALL
  SELECT workspace_id, 'file', id, 'folder', folder_id, 'in_folder', 'structure'
  FROM artifacts WHERE folder_id IS NOT NULL
  UNION ALL
  SELECT workspace_id, 'folder', id, 'folder', parent_id, 'in_folder', 'structure'
  FROM folders WHERE parent_id IS NOT NULL;
