//! What a file's own properties say, kept in its metadata under `document` (V0.11.283).

use super::*;
use repomemo_domain::DocumentFacts;

impl StorageEngine {
    /// Keeps what a file says about itself, or forgets it when it says nothing now.
    pub async fn set_document_facts(&self, artifact_id: &str, facts: Option<&DocumentFacts>) -> Result<()> {
        let backend = self.db.backend();
        match facts {
            Some(facts) => self
                .db
                .write(format!(
                    "UPDATE artifacts SET metadata_json = {} WHERE id = ?1",
                    dialect::json_put(backend, "metadata_json", "document", "?2")
                ))
                .bind(artifact_id)
                .bind(serde_json::to_string(facts)?),
            None => self
                .db
                .write(format!(
                    "UPDATE artifacts SET metadata_json = {} WHERE id = ?1 AND {} IS NOT NULL",
                    dialect::json_drop(backend, "metadata_json", "document"),
                    dialect::json_text(backend, "metadata_json", "$.document")
                ))
                .bind(artifact_id),
        }
        .execute()
        .await?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    crate::tests_postgres::on_both! {
        async fn a_file_keeps_what_its_properties_say(storage) {
            let (_, _, file) = crate::tests_postgres::person_workspace_file(storage, "guide.md").await;
            for author in ["Ada", "Grace \"G\" O'Hopper"] {
                let facts = DocumentFacts {
                    title: None,
                    author: Some(author.to_owned()),
                    created: Some("2026-12-23".to_owned()),
                    modified: None,
                };
                storage.set_document_facts(&file, Some(&facts)).await.unwrap();
                let metadata = storage.get_artifact(&file).await.unwrap().metadata;
                assert_eq!((&metadata["document"]["author"], &metadata["kept"]), (&author.into(), &true.into()));
            }
            storage.set_document_facts(&file, None).await.unwrap();
            storage.set_document_facts(&file, None).await.unwrap();
            assert_eq!(storage.get_artifact(&file).await.unwrap().metadata, serde_json::json!({ "kept": true }));
        }
    }
}
