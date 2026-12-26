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

    /// The files of a workspace that were read in part (V0.14.16), by path: id, path and what was left out.
    pub async fn partly_read_files(&self, workspace_id: &str) -> Result<Vec<(String, String, Vec<String>)>> {
        let left_out = dialect::json_text(self.db.backend(), "metadata_json", "$.document.reading.left_out");
        let rows = self
            .db
            .read(format!(
                "SELECT id, path, {left_out} FROM artifacts \
                 WHERE workspace_id = ?1 AND indexed_at IS NOT NULL AND COALESCE({left_out}, '[]') <> '[]' ORDER BY path, id"
            ))
            .bind(workspace_id)
            .fetch_all_as::<(String, String, String)>()
            .await?;
        rows.into_iter()
            .map(|(id, path, left_out)| Ok((id, path, serde_json::from_str(&left_out)?)))
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    crate::tests_postgres::on_both! {
        async fn a_file_keeps_what_its_properties_say(storage) {
            let (_, workspace, file) = crate::tests_postgres::person_workspace_file(storage, "guide.md").await;
            for author in ["Ada", "Grace \"G\" O'Hopper"] {
                let facts = DocumentFacts {
                    title: None,
                    author: Some(author.to_owned()),
                    created: Some("2026-12-23".to_owned()),
                    ..Default::default()
                };
                storage.set_document_facts(&file, Some(&facts)).await.unwrap();
                let metadata = storage.get_artifact(&file).await.unwrap().metadata;
                assert_eq!((&metadata["document"]["author"], &metadata["kept"]), (&author.into(), &true.into()));
            }
            for (left_out, listed) in [(vec![], 0), (vec!["Slides after the first 500 of 612 were not read.".to_owned()], 1)] {
                let reading = repomemo_domain::DocumentReading { characters: 9, left_out: left_out.clone(), ..Default::default() };
                let facts = DocumentFacts { reading: Some(reading), ..Default::default() };
                storage.set_document_facts(&file, Some(&facts)).await.unwrap();
                storage.db.write("UPDATE artifacts SET indexed_at = 'now' WHERE id = ?1").bind(&file).execute().await.unwrap();
                let partly = storage.partly_read_files(&workspace).await.unwrap();
                assert_eq!(partly.len(), listed);
                assert!(partly.iter().all(|(id, _, said)| *id == file && *said == left_out));
            }
            storage.set_document_facts(&file, None).await.unwrap();
            storage.set_document_facts(&file, None).await.unwrap();
            assert_eq!(storage.get_artifact(&file).await.unwrap().metadata, serde_json::json!({ "kept": true }));
        }
    }
}
