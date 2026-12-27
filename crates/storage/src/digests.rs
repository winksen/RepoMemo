//! What each file says in a few sentences (V0.14.109).

use super::*;
use repomemo_domain::FileDigest;

/// The files that can have a digest: read, and neither code nor a picture nor a whole repository.
const DIGESTED: &str = "artifacts.type NOT IN ('code_file', 'image', 'repository') \
     AND EXISTS (SELECT 1 FROM chunks WHERE chunks.artifact_id = artifacts.id)";

/// A file that waits for its digest.
pub struct Undigested {
    pub artifact_id: String,
    pub title: String,
    pub content_hash: String,
}

impl StorageEngine {
    /// The files without a digest of what they say now, the newest first.
    pub async fn undigested_files(&self, workspace_id: &str) -> Result<Vec<Undigested>> {
        let rows = self
            .db
            .read(format!(
                "SELECT artifacts.id, artifacts.title, artifacts.content_hash FROM artifacts \
                 WHERE artifacts.workspace_id = ?1 AND {DIGESTED} AND NOT EXISTS (SELECT 1 FROM artifact_digests AS made \
                 WHERE made.artifact_id = artifacts.id AND made.content_hash = artifacts.content_hash) \
                 ORDER BY artifacts.updated_at DESC, artifacts.id"
            ))
            .bind(workspace_id)
            .fetch_all_as::<(String, String, String)>()
            .await?;
        let file = |(artifact_id, title, content_hash)| Undigested {
            artifact_id,
            title,
            content_hash,
        };
        Ok(rows.into_iter().map(file).collect())
    }

    /// How many files can have a digest.
    pub async fn digestible_files(&self, workspace_id: &str) -> Result<i64> {
        Ok(self
            .db
            .read(format!(
                "SELECT COUNT(*) FROM artifacts WHERE workspace_id = ?1 AND {DIGESTED}"
            ))
            .bind(workspace_id)
            .scalar::<i64>()
            .await?)
    }

    pub async fn keep_digest(&self, artifact_id: &str, content_hash: &str, digest: &FileDigest) -> Result<()> {
        self.db
            .write(
                "INSERT INTO artifact_digests (artifact_id, content_hash, summary, key_terms, questions, model, made_at) \
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7) ON CONFLICT(artifact_id) DO UPDATE SET \
                 content_hash = excluded.content_hash, summary = excluded.summary, key_terms = excluded.key_terms, \
                 questions = excluded.questions, model = excluded.model, made_at = excluded.made_at",
            )
            .bind(artifact_id)
            .bind(content_hash)
            .bind(&digest.summary)
            .bind(serde_json::json!(digest.key_terms).to_string())
            .bind(serde_json::json!(digest.questions).to_string())
            .bind(&digest.model)
            .bind(Utc::now().to_rfc3339())
            .execute()
            .await?;
        self.refresh_search_context(&[artifact_id.to_owned()]).await
    }

    /// The digest of what a file says now.
    pub async fn file_digest(&self, artifact_id: &str) -> Result<Option<FileDigest>> {
        let found = self
            .db
            .read(
                "SELECT made.summary, made.key_terms, made.questions, made.model, made.made_at \
                 FROM artifact_digests AS made JOIN artifacts ON artifacts.id = made.artifact_id \
                 WHERE made.artifact_id = ?1 AND made.content_hash = artifacts.content_hash AND made.summary <> ''",
            )
            .bind(artifact_id)
            .fetch_optional_as::<(String, String, String, String, String)>()
            .await?;
        Ok(found.map(|(summary, key_terms, questions, model, made_at)| FileDigest {
            summary,
            key_terms: serde_json::from_str(&key_terms).unwrap_or_default(),
            questions: serde_json::from_str(&questions).unwrap_or_default(),
            model,
            made_at,
        }))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tests_postgres::{add_passage, on_both, person_workspace_file};

    on_both! {
        async fn a_digest_is_kept_until_the_file_changes(storage) {
            let (_, workspace, file) = person_workspace_file(storage, "guide.md").await;
            assert!(storage.undigested_files(&workspace).await.unwrap().is_empty());
            add_passage(storage, &workspace, &file, "Harbour", "The harbour closes at six").await;
            let waiting = storage.undigested_files(&workspace).await.unwrap().remove(0);
            assert_eq!((waiting.artifact_id.as_str(), storage.digestible_files(&workspace).await.unwrap()), (file.as_str(), 1));
            let digest = FileDigest {
                summary: "When the harbour closes.".into(),
                key_terms: vec!["harbour".into()],
                questions: vec!["When does the harbour close?".into()],
                model: "m".into(),
                ..Default::default()
            };
            storage.keep_digest(&file, &waiting.content_hash, &digest).await.unwrap();
            assert!(storage.undigested_files(&workspace).await.unwrap().is_empty());
            assert_eq!(storage.file_digest(&file).await.unwrap().unwrap().questions, digest.questions);
            let asked = SearchRequest { workspace_id: workspace.clone(), query: "when".into(), ..Default::default() };
            assert_eq!(storage.search_chunks(&asked, "\"when\"").await.unwrap().len(), 1);
            storage.keep_digest(&file, "what it said before", &digest).await.unwrap();
            assert!(storage.file_digest(&file).await.unwrap().is_none());
            assert!(storage.search_chunks(&asked, "\"when\"").await.unwrap().is_empty());
            assert_eq!(storage.undigested_files(&workspace).await.unwrap().len(), 1);
        }
    }
}
