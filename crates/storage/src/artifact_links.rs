//! The links written in documents (V0.11.288), and the files that link to one.

use super::*;

/// Whether the link in `artifact_links` points at the file in `target`: by its id, its path, or its name with or without
/// `.md`.
const LINK_MATCHES: &str = "((artifact_links.kind = 'id' AND artifact_links.target = target.id) \
     OR (artifact_links.kind = 'path' AND artifact_links.target = lower(target.path)) \
     OR (artifact_links.kind = 'name' AND artifact_links.target IN (lower(target.title), \
         replace(lower(target.title), '.md', ''))))";

impl StorageEngine {
    /// Replaces the links of a document with the ones it holds now.
    pub async fn replace_artifact_links(
        &self,
        workspace_id: &str,
        from_artifact_id: &str,
        links: &[(&str, &str)],
    ) -> Result<()> {
        let mut tx = self.db.writer().begin().await?;
        sqlx::query("DELETE FROM artifact_links WHERE from_artifact_id = ?1")
            .bind(from_artifact_id)
            .execute(&mut *tx)
            .await?;
        for (kind, target) in links {
            sqlx::query(
                "INSERT OR IGNORE INTO artifact_links (workspace_id, from_artifact_id, kind, target) \
                 VALUES (?1, ?2, ?3, ?4)",
            )
            .bind(workspace_id)
            .bind(from_artifact_id)
            .bind(*kind)
            .bind(*target)
            .execute(&mut *tx)
            .await?;
        }
        tx.commit().await?;
        Ok(())
    }

    /// Every link of a workspace: the linking file, the kind and the target.
    pub async fn workspace_links(&self, workspace_id: &str) -> Result<Vec<(String, String, String)>> {
        Ok(sqlx::query_as::<_, (String, String, String)>(
            "SELECT from_artifact_id, kind, target FROM artifact_links WHERE workspace_id = ?1 \
             ORDER BY from_artifact_id, kind, target",
        )
        .bind(workspace_id)
        .fetch_all(self.reader())
        .await?)
    }

    /// The documents that link to a file, the most recently changed first.
    pub async fn artifact_backlinks(&self, artifact_id: &str) -> Result<Vec<MentionRow>> {
        let rows = sqlx::query(sqlx::AssertSqlSafe(format!(
            "SELECT DISTINCT artifacts.id, artifacts.title, artifacts.type AS artifact_type, artifacts.path, \
                    artifacts.updated_at \
             FROM artifacts AS target \
             JOIN artifact_links ON artifact_links.workspace_id = target.workspace_id AND {LINK_MATCHES} \
             JOIN artifacts ON artifacts.id = artifact_links.from_artifact_id \
             WHERE target.id = ?1 AND artifacts.id <> target.id \
             ORDER BY artifacts.updated_at DESC LIMIT 200"
        )))
        .bind(artifact_id)
        .fetch_all(self.reader())
        .await?;
        Ok(rows
            .into_iter()
            .map(|row| MentionRow {
                artifact_id: row.get("id"),
                title: row.get("title"),
                artifact_type: artifact_type_from_db(&row.get::<String, _>("artifact_type")),
                path: row.get("path"),
                kind: "link".to_owned(),
                label: String::new(),
            })
            .collect())
    }
}
