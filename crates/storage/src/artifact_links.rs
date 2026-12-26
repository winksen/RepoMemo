//! The links written in documents (V0.11.288), and the files that link to one.

use super::*;

/// Whether the link in `artifact_links` points at the file in `target`: by its id, its path, or its name with or without
/// `.md`.
const LINK_MATCHES: &str = "((artifact_links.kind = 'id' AND artifact_links.target = target.id) \
     OR (artifact_links.kind IN ('path', 'import') AND artifact_links.target = lower(target.path)) \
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
        let mut tx = self.db.begin().await?;
        tx.query("DELETE FROM artifact_links WHERE from_artifact_id = ?1")
            .bind(from_artifact_id)
            .execute()
            .await?;
        for (kind, target) in links {
            tx.query(
                "INSERT INTO artifact_links (workspace_id, from_artifact_id, kind, target) \
                 VALUES (?1, ?2, ?3, ?4) ON CONFLICT DO NOTHING",
            )
            .bind(workspace_id)
            .bind(from_artifact_id)
            .bind(*kind)
            .bind(*target)
            .execute()
            .await?;
        }
        tx.commit().await?;
        Ok(())
    }

    /// Every link of a workspace: the linking file, the kind and the target.
    pub async fn workspace_links(&self, workspace_id: &str) -> Result<Vec<(String, String, String)>> {
        Ok(self
            .db
            .read(
                "SELECT from_artifact_id, kind, target FROM artifact_links WHERE workspace_id = ?1 \
             ORDER BY from_artifact_id, kind, target",
            )
            .bind(workspace_id)
            .fetch_all_as::<(String, String, String)>()
            .await?)
    }

    /// The documents that link to a file and the code that imports it, the most recently changed first.
    pub async fn artifact_backlinks(&self, artifact_id: &str) -> Result<Vec<MentionRow>> {
        self.links_of(
            artifact_id,
            "artifacts.id = artifact_links.from_artifact_id",
            "target.id = ?1",
        )
        .await
    }

    /// The files a source file imports (V0.14.71).
    pub async fn artifact_imports(&self, artifact_id: &str) -> Result<Vec<MentionRow>> {
        self.links_of(
            artifact_id,
            "artifacts.id = target.id",
            "artifact_links.from_artifact_id = ?1 AND artifact_links.kind = 'import'",
        )
        .await
    }

    async fn links_of(&self, artifact_id: &str, shown: &str, wanted: &str) -> Result<Vec<MentionRow>> {
        let rows = self
            .db
            .read(format!(
                "SELECT DISTINCT artifacts.id, artifacts.title, artifacts.type, artifacts.path, artifacts.updated_at, \
             CASE WHEN artifact_links.kind = 'import' THEN 'import' ELSE 'link' END \
             FROM artifacts AS target \
             JOIN artifact_links ON artifact_links.workspace_id = target.workspace_id AND {LINK_MATCHES} \
             JOIN artifacts ON {shown} \
             WHERE {wanted} AND artifact_links.from_artifact_id <> target.id \
             ORDER BY artifacts.updated_at DESC, artifacts.id LIMIT 200"
            ))
            .bind(artifact_id)
            .fetch_all_as::<(String, String, String, String, String, String)>()
            .await?;
        Ok(rows
            .into_iter()
            .map(|(artifact_id, title, artifact_type, path, _, kind)| MentionRow {
                artifact_id,
                title,
                artifact_type: artifact_type_from_db(&artifact_type),
                path,
                kind,
                label: String::new(),
            })
            .collect())
    }
}

#[cfg(test)]
mod tests {
    crate::tests_postgres::on_both! {
        async fn a_file_knows_which_documents_link_to_it(storage) {
            let (_, workspace, guide) = crate::tests_postgres::person_workspace_file(storage, "Guide.md").await;
            let start = crate::tests_postgres::add_file(storage, &workspace, "start.md").await;
            for link in [("path", "guide.md"), ("name", "guide"), ("name", "guide.md"), ("id", guide.as_str())] {
                storage.replace_artifact_links(&workspace, &start, &[link, link]).await.unwrap();
                assert_eq!(storage.workspace_links(&workspace).await.unwrap().len(), 1);
                let back = storage.artifact_backlinks(&guide).await.unwrap();
                assert_eq!(back.iter().map(|row| row.title.as_str()).collect::<Vec<_>>(), ["start.md"], "{link:?}");
            }
            storage.replace_artifact_links(&workspace, &start, &[("import", "guide.md")]).await.unwrap();
            assert_eq!(storage.artifact_backlinks(&guide).await.unwrap()[0].kind, "import");
            assert_eq!(storage.artifact_imports(&start).await.unwrap()[0].title, "Guide.md");
            storage.replace_artifact_links(&workspace, &start, &[]).await.unwrap();
            assert!(storage.artifact_backlinks(&guide).await.unwrap().is_empty());
        }
    }
}
