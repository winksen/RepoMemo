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
}
