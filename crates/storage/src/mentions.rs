//! Storage for what issues and pull requests mention (roadmap F17d, V0.2.30).

use std::collections::HashMap;

use anyhow::Result;
use repomemo_domain::ArtifactType;
use serde_json::Value;

use super::{artifact_type_from_db, StorageEngine};

/// One mention to store, from an item to a file artifact.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct MentionWrite {
    pub to_artifact_id: String,
    /// `file`, `symbol` or `commit`.
    pub kind: String,
    pub label: String,
}

/// A mention as a page shows it.
#[derive(Debug, Clone)]
pub struct MentionRow {
    /// The artifact on the other end: the item that names a file, or the
    /// file an item names.
    pub artifact_id: String,
    pub title: String,
    pub artifact_type: ArtifactType,
    pub path: String,
    pub kind: String,
    pub label: String,
}

/// The files a workspace's repositories hold, for resolving mentions.
#[derive(Debug, Clone, Default)]
pub struct WorkspaceFileIndex {
    /// `(artifact id, path, the commit that last changed it)`
    pub files: Vec<(String, String, Option<String>)>,
    /// Symbol name → the file artifacts that define it.
    pub symbols: HashMap<String, Vec<String>>,
}

impl StorageEngine {
    /// Every tracked file of the workspace's repositories and every symbol
    /// defined in them.
    pub async fn workspace_file_index(&self, workspace_id: &str) -> Result<WorkspaceFileIndex> {
        let files = self
            .db
            .read(
                r#"SELECT repo_files.artifact_id, repo_files.path, repo_files.last_change_commit
               FROM repo_files JOIN artifacts ON artifacts.id = repo_files.artifact_id
               WHERE artifacts.workspace_id = ?1 AND repo_files.removed_at IS NULL
               ORDER BY repo_files.path, repo_files.artifact_id"#,
            )
            .bind(workspace_id)
            .fetch_all_as()
            .await?;
        let rows = self
            .db
            .read(
                r#"SELECT symbols.name, symbols.artifact_id
               FROM symbols JOIN repo_files ON repo_files.artifact_id = symbols.artifact_id
               WHERE symbols.workspace_id = ?1 AND repo_files.removed_at IS NULL
                 AND length(symbols.name) >= 4
               ORDER BY symbols.name, symbols.artifact_id"#,
            )
            .bind(workspace_id)
            .fetch_all_as::<(String, String)>()
            .await?;
        let mut symbols: HashMap<String, Vec<String>> = HashMap::new();
        for (name, artifact_id) in rows {
            let entry = symbols.entry(name).or_default();
            if !entry.contains(&artifact_id) {
                entry.push(artifact_id);
            }
        }
        Ok(WorkspaceFileIndex { files, symbols })
    }

    /// The items a workspace's connectors keep, with their metadata.
    pub async fn list_connector_item_metadata(&self, workspace_id: &str, limit: i64) -> Result<Vec<(String, Value)>> {
        let rows = self
            .db
            .read(
                r#"SELECT artifacts.id, artifacts.metadata_json
               FROM connector_items JOIN artifacts ON artifacts.id = connector_items.artifact_id
               WHERE artifacts.workspace_id = ?1
               ORDER BY artifacts.updated_at DESC, artifacts.id LIMIT ?2"#,
            )
            .bind(workspace_id)
            .bind(limit)
            .fetch_all_as::<(String, String)>()
            .await?;
        Ok(rows
            .into_iter()
            .map(|(id, metadata)| {
                let metadata =
                    serde_json::from_str::<Value>(&metadata).unwrap_or_else(|_| Value::Object(Default::default()));
                (id, metadata)
            })
            .collect())
    }

    /// Replaces what an item mentions. Returns how many it now names.
    pub async fn replace_mentions(
        &self,
        workspace_id: &str,
        from_artifact_id: &str,
        mentions: &[MentionWrite],
    ) -> Result<usize> {
        let mut tx = self.db.begin().await?;
        tx.query("DELETE FROM artifact_mentions WHERE from_artifact_id = ?1")
            .bind(from_artifact_id)
            .execute()
            .await?;
        for mention in mentions {
            tx.query(
                r#"INSERT INTO artifact_mentions
                   (workspace_id, from_artifact_id, to_artifact_id, kind, label)
                   VALUES (?1, ?2, ?3, ?4, ?5) ON CONFLICT DO NOTHING"#,
            )
            .bind(workspace_id)
            .bind(from_artifact_id)
            .bind(&mention.to_artifact_id)
            .bind(&mention.kind)
            .bind(&mention.label)
            .execute()
            .await?;
        }
        tx.commit().await?;
        Ok(mentions.len())
    }

    /// The items that name an artifact (`incoming`), or what an item names.
    pub async fn artifact_mentions(&self, artifact_id: &str, incoming: bool) -> Result<Vec<MentionRow>> {
        let (join, filter) = if incoming {
            ("artifact_mentions.from_artifact_id", "artifact_mentions.to_artifact_id")
        } else {
            ("artifact_mentions.to_artifact_id", "artifact_mentions.from_artifact_id")
        };
        let rows = self
            .db
            .read(format!(
                r#"SELECT artifacts.id, artifacts.title, artifacts.type, artifacts.path,
                      artifact_mentions.kind, artifact_mentions.label
               FROM artifact_mentions JOIN artifacts ON artifacts.id = {join}
               WHERE {filter} = ?1
               ORDER BY artifacts.updated_at DESC, artifact_mentions.kind, artifact_mentions.label, artifacts.id
               LIMIT 200"#
            ))
            .bind(artifact_id)
            .fetch_all_as::<(String, String, String, String, String, String)>()
            .await?;
        Ok(rows
            .into_iter()
            .map(|(artifact_id, title, artifact_type, path, kind, label)| MentionRow {
                artifact_id,
                title,
                artifact_type: artifact_type_from_db(&artifact_type),
                path,
                kind,
                label,
            })
            .collect())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    crate::tests_postgres::on_both! {
        async fn a_mention_is_read_from_both_ends(storage) {
            let (_, workspace, file) = crate::tests_postgres::person_workspace_file(storage, "guide.md").await;
            let issue = crate::tests_postgres::add_file(storage, &workspace, "issue.md").await;
            let source = storage.get_artifact(&file).await.unwrap().summary.source_id;
            for sql in [
                "INSERT INTO repo_files (source_id, path, artifact_id, blob_sha, commit_sha, last_change_commit, updated_at) VALUES (?2, 'guide.md', ?1, '', 'c1', 'c1', '')",
                "INSERT INTO symbols (id, artifact_id, workspace_id, kind, name) VALUES ('s1', ?1, ?3, 'function', 'retry')",
                "INSERT INTO symbols (id, artifact_id, workspace_id, kind, name) VALUES ('s2', ?1, ?3, 'function', 'run')",
            ] {
                let used = |mark: &str, value: &str| if sql.contains(mark) { value.to_owned() } else { String::new() };
                let sql = sql.replace("?1", &format!("'{file}'")).replace("?2", &format!("'{}'", used("?2", &source)));
                let sql = sql.replace("?3", &format!("'{workspace}'"));
                storage.db.write(sql).execute().await.unwrap();
            }
            storage
                .db
                .write("INSERT INTO connector_items (source_id, external_id, artifact_id, kind, state, content_hash, remote_updated_at, updated_at) VALUES (?1, 'issue:1', ?2, 'issue', 'open', '', '', '')")
                .bind(&source)
                .bind(&issue)
                .execute()
                .await
                .unwrap();
            let index = storage.workspace_file_index(&workspace).await.unwrap();
            assert_eq!(index.files, [(file.clone(), "guide.md".to_owned(), Some("c1".to_owned()))]);
            assert_eq!((index.symbols.len(), &index.symbols["retry"]), (1, &vec![file.clone()]));
            let items = storage.list_connector_item_metadata(&workspace, 10).await.unwrap();
            assert_eq!((items[0].0.as_str(), &items[0].1["kept"]), (issue.as_str(), &true.into()));

            let named = MentionWrite { to_artifact_id: file.clone(), kind: "file".to_owned(), label: "guide.md".to_owned() };
            storage.replace_mentions(&workspace, &issue, &[named.clone(), named]).await.unwrap();
            let from_file = storage.artifact_mentions(&file, true).await.unwrap();
            assert_eq!(from_file.iter().map(|row| row.title.as_str()).collect::<Vec<_>>(), ["issue.md"]);
            assert_eq!(storage.artifact_mentions(&issue, false).await.unwrap()[0].artifact_id, file);
            storage.replace_mentions(&workspace, &issue, &[]).await.unwrap();
            assert!(storage.artifact_mentions(&file, true).await.unwrap().is_empty());
        }
    }
}
