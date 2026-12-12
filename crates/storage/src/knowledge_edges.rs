//! How things relate (V0.11.292), read from the `knowledge_edges` view.

use super::*;
use repomemo_domain::KnowledgeRelation;

/// The most relations of one thing returned.
const MAX_RELATIONS: i64 = 500;

impl StorageEngine {
    /// Every relation the thing takes part in, as source or target: a `file`, `card`, `task`, `project` or `folder`.
    /// The relations of the workspace only, whatever the id.
    pub async fn edges_for(&self, workspace_id: &str, kind: &str, id: &str) -> Result<Vec<KnowledgeRelation>> {
        let rows = sqlx::query_as::<_, (String, String, String, String, String, String)>(
            "SELECT DISTINCT source_kind, source_id, target_kind, target_id, relation, origin \
             FROM knowledge_edges \
             WHERE workspace_id = ?1 AND ((source_kind = ?2 AND source_id = ?3) OR (target_kind = ?2 AND target_id = ?3)) \
             ORDER BY relation, source_id, target_id LIMIT ?4",
        )
        .bind(workspace_id)
        .bind(kind)
        .bind(id)
        .bind(MAX_RELATIONS)
        .fetch_all(self.reader())
        .await?;
        Ok(rows
            .into_iter()
            .map(
                |(source_kind, source_id, target_kind, target_id, relation, origin)| KnowledgeRelation {
                    source_kind,
                    source_id,
                    target_kind,
                    target_id,
                    relation,
                    origin,
                },
            )
            .collect())
    }

    /// The links between files of a workspace that the map draws: source, target and relation (`links_to`, `mentions`
    /// or `superseded_by`).
    pub async fn file_edges(&self, workspace_id: &str) -> Result<Vec<(String, String, String)>> {
        Ok(sqlx::query_as::<_, (String, String, String)>(
            "SELECT DISTINCT source_id, target_id, relation FROM knowledge_edges \
             WHERE workspace_id = ?1 AND source_kind = 'file' AND target_kind = 'file' \
               AND relation IN ('links_to', 'mentions', 'superseded_by') \
             ORDER BY source_id, target_id LIMIT 5000",
        )
        .bind(workspace_id)
        .fetch_all(self.reader())
        .await?)
    }

    /// The opening of every indexed file of a workspace (its first passages), by file.
    pub async fn chunk_openings(&self, workspace_id: &str) -> Result<std::collections::HashMap<String, String>> {
        let rows = sqlx::query_as::<_, (String, String)>(
            "SELECT artifact_id, text FROM chunks WHERE workspace_id = ?1 AND chunk_index < 20 \
             ORDER BY artifact_id, chunk_index",
        )
        .bind(workspace_id)
        .fetch_all(self.reader())
        .await?;
        let mut openings = std::collections::HashMap::<String, String>::new();
        for (artifact_id, text) in rows {
            let opening = openings.entry(artifact_id).or_default();
            opening.push_str(&text);
            opening.push('\n');
        }
        Ok(openings)
    }

    /// The folder of every file that sits in one: its id and name, by file.
    pub async fn file_folders(
        &self,
        workspace_id: &str,
    ) -> Result<std::collections::HashMap<String, (String, String)>> {
        Ok(sqlx::query_as::<_, (String, String, String)>(
            "SELECT artifacts.id, folders.id, folders.name FROM artifacts \
             JOIN folders ON folders.id = artifacts.folder_id WHERE artifacts.workspace_id = ?1",
        )
        .bind(workspace_id)
        .fetch_all(self.reader())
        .await?
        .into_iter()
        .map(|(file, folder, name)| (file, (folder, name)))
        .collect())
    }

    /// The names of things of one kind in a workspace, by id. A thing that is gone has no entry.
    pub async fn relation_titles(
        &self,
        workspace_id: &str,
        kind: &str,
        ids: &[String],
    ) -> Result<std::collections::HashMap<String, String>> {
        let (table, column) = match kind {
            "file" => ("artifacts", "title"),
            "card" => ("memory_cards", "title"),
            "task" => ("workspace_tasks", "title"),
            "project" => ("workspace_projects", "name"),
            "folder" => ("folders", "name"),
            _ => return Ok(Default::default()),
        };
        if ids.is_empty() {
            return Ok(Default::default());
        }
        let mut query = QueryBuilder::<Sqlite>::new(format!("SELECT id, {column} FROM {table} WHERE workspace_id = "));
        query.push_bind(workspace_id);
        query.push(" AND id IN (");
        let mut separated = query.separated(", ");
        for id in ids {
            separated.push_bind(id);
        }
        separated.push_unseparated(")");
        Ok(query
            .build_query_as::<(String, String)>()
            .fetch_all(self.reader())
            .await?
            .into_iter()
            .collect())
    }
}
