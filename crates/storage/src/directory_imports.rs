//! The ledger of a directory import (V0.8.11).

use super::*;

/// A file of an earlier run of the same import.
#[derive(Debug, Clone)]
pub struct ImportedFile {
    pub artifact_id: String,
    pub source_hash: String,
}

impl StorageEngine {
    /// What earlier runs of an import brought in, by path.
    pub async fn directory_import_files(
        &self,
        workspace_id: &str,
        source_key: &str,
    ) -> Result<std::collections::HashMap<String, ImportedFile>> {
        let rows = self.db.read(
            "SELECT path, artifact_id, source_hash FROM directory_imports WHERE workspace_id = ?1 AND source_key = ?2",
        )
        .bind(workspace_id)
        .bind(source_key)
        .fetch_all_as::<(String, String, String)>()
        .await?;
        Ok(rows
            .into_iter()
            .map(|(path, artifact_id, source_hash)| {
                (
                    path,
                    ImportedFile {
                        artifact_id,
                        source_hash,
                    },
                )
            })
            .collect())
    }

    /// Records a file as done, so the next run skips it when it is unchanged.
    pub async fn record_directory_import_file(
        &self,
        workspace_id: &str,
        source_key: &str,
        path: &str,
        artifact_id: &str,
        source_hash: &str,
    ) -> Result<()> {
        self.db
            .write(
                r#"INSERT INTO directory_imports (workspace_id, source_key, path, artifact_id, source_hash, updated_at)
               VALUES (?1, ?2, ?3, ?4, ?5, ?6)
               ON CONFLICT(workspace_id, source_key, path) DO UPDATE SET artifact_id = excluded.artifact_id,
                 source_hash = excluded.source_hash, updated_at = excluded.updated_at"#,
            )
            .bind(workspace_id)
            .bind(source_key)
            .bind(path)
            .bind(artifact_id)
            .bind(source_hash)
            .bind(Utc::now().to_rfc3339())
            .execute()
            .await?;
        Ok(())
    }

    /// The folder of a name under a parent, made when it is not there yet.
    pub async fn ensure_folder(
        &self,
        workspace_id: &str,
        parent_id: Option<&str>,
        name: &str,
        created_by: Option<&str>,
    ) -> Result<String> {
        let found = self
            .list_folders(workspace_id)
            .await?
            .into_iter()
            .find(|folder| folder.parent_id.as_deref() == parent_id && folder.name == name);
        match found {
            Some(folder) => Ok(folder.id),
            None => Ok(self.create_folder(workspace_id, parent_id, name, created_by).await?.id),
        }
    }
}

#[cfg(test)]
mod tests {
    crate::tests_postgres::on_both! {
        async fn a_second_run_knows_what_the_first_brought_in(storage) {
            let (_, workspace, file) = crate::tests_postgres::person_workspace_file(storage, "guide.md").await;
            for hash in ["h1", "h2"] {
                storage.record_directory_import_file(&workspace, "docs", "guide.md", &file, hash).await.unwrap();
            }
            let known = storage.directory_import_files(&workspace, "docs").await.unwrap();
            assert_eq!((known.len(), known["guide.md"].source_hash.as_str()), (1, "h2"));
            assert!(storage.directory_import_files(&workspace, "other").await.unwrap().is_empty());

            let top = storage.ensure_folder(&workspace, None, "Docs", None).await.unwrap();
            let below = storage.ensure_folder(&workspace, Some(&top), "Docs", None).await.unwrap();
            assert_ne!(top, below);
            assert_eq!(storage.ensure_folder(&workspace, Some(&top), "Docs", None).await.unwrap(), below);
        }
    }
}
