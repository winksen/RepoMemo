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

    /// The thread each of these mails belongs to (V0.14.35); a file that is no mail has none.
    pub async fn mail_threads(&self, artifact_ids: &[String]) -> Result<HashMap<String, String>> {
        if artifact_ids.is_empty() {
            return Ok(HashMap::new());
        }
        let root = dialect::json_text(self.db.backend(), "metadata_json", "$.document.thread.root");
        let mut query = db::Statement::new(format!(
            "SELECT id, {root} FROM artifacts WHERE {root} IS NOT NULL AND id IN "
        ));
        query.push_list(artifact_ids);
        let rows: Vec<(String, String)> = self.db.read_statement(query).fetch_all_as().await?;
        Ok(rows.into_iter().collect())
    }

    /// What is kept beside a file.
    pub async fn artifact_metadata(&self, artifact_id: &str) -> Result<Value> {
        let query = self
            .db
            .read("SELECT metadata_json FROM artifacts WHERE id = ?1")
            .bind(artifact_id);
        let metadata: Option<String> = query.scalar_optional().await?;
        Ok(metadata
            .and_then(|text| serde_json::from_str(&text).ok())
            .unwrap_or_default())
    }

    /// Which of these files a program wrote, by what their first passage was marked with when they were read (V0.14.70).
    pub async fn generated_files(&self, artifact_ids: &[String]) -> Result<std::collections::HashSet<String>> {
        if artifact_ids.is_empty() {
            return Ok(Default::default());
        }
        let generated = dialect::json_text(self.db.backend(), "metadata_json", "$.generated");
        let mut query = db::Statement::new(format!(
            "SELECT artifact_id FROM chunks WHERE {generated} = 'yes' AND artifact_id IN "
        ));
        query.push_list(artifact_ids);
        let rows: Vec<(String,)> = self.db.read_statement(query).fetch_all_as().await?;
        Ok(rows.into_iter().map(|(id,)| id).collect())
    }

    /// The mails of a file's thread in its workspace, itself too, in the order they were sent, at most 200.
    pub async fn mail_thread(&self, artifact_id: &str) -> Result<Vec<MentionRow>> {
        let backend = self.db.backend();
        let field = |table: &str, path: &str| {
            dialect::json_text(
                backend,
                &format!("{table}.metadata_json"),
                &format!("$.document.{path}"),
            )
        };
        type Mail = (String, String, String, String, Option<String>, Option<String>);
        let rows: Vec<Mail> = self
            .db
            .read(format!(
                "SELECT mail.id, mail.title, mail.type, mail.path, {}, {} FROM artifacts AS this \
                 JOIN artifacts AS mail ON mail.workspace_id = this.workspace_id AND {} = {} \
                 WHERE this.id = ?1 AND (lower(mail.path) LIKE '%.eml' OR lower(mail.path) LIKE '%.msg') \
                 ORDER BY CAST({} AS BIGINT), mail.path, mail.id LIMIT 200",
                field("mail", "author"),
                field("mail", "created"),
                field("mail", "thread.root"),
                field("this", "thread.root"),
                field("mail", "thread.sent"),
            ))
            .bind(artifact_id)
            .fetch_all_as()
            .await?;
        Ok(rows
            .into_iter()
            .map(|(artifact_id, title, artifact_type, path, author, day)| MentionRow {
                artifact_id,
                title,
                artifact_type: artifact_type_from_db(&artifact_type),
                path,
                kind: "thread".to_owned(),
                label: [author, day].into_iter().flatten().collect::<Vec<_>>().join(", "),
            })
            .collect())
    }

    /// The files of a workspace that were read in part (V0.14.16), by path: id, path and what was left out.
    /// `among` narrows them to these ids when it is not empty.
    pub async fn partly_read_files(
        &self,
        workspace_id: &str,
        among: &[String],
    ) -> Result<Vec<(String, String, Vec<String>)>> {
        let left_out = dialect::json_text(self.db.backend(), "metadata_json", "$.document.reading.left_out");
        let mut query = db::Statement::new(format!(
            "SELECT id, path, {left_out} FROM artifacts \
             WHERE indexed_at IS NOT NULL AND COALESCE({left_out}, '[]') <> '[]' AND workspace_id = "
        ));
        query.push_bind(workspace_id);
        if !among.is_empty() {
            query.push(" AND id IN ");
            query.push_list(among);
        }
        query.push(" ORDER BY path, id");
        let rows: Vec<(String, String, String)> = self.db.read_statement(query).fetch_all_as().await?;
        rows.into_iter()
            .map(|(id, path, left_out)| Ok((id, path, serde_json::from_str(&left_out)?)))
            .collect()
    }

    /// The files of a workspace that a search does not see yet (V0.14.17), those that failed first, at most `limit`: id, path and why
    /// indexing failed, or nothing while they wait for it.
    pub async fn files_not_searchable(
        &self,
        workspace_id: &str,
        limit: i64,
    ) -> Result<Vec<(String, String, Option<String>)>> {
        Ok(self
            .db
            .read(format!(
                "SELECT artifacts.id, artifacts.path, failures.message FROM artifacts \
                 LEFT JOIN artifact_index_failures failures ON failures.artifact_id = artifacts.id \
                 WHERE artifacts.workspace_id = ?1 AND artifacts.indexed_at IS NULL AND {NOT_QUARANTINED} \
                 ORDER BY CASE WHEN failures.message IS NULL THEN 1 ELSE 0 END, artifacts.path, artifacts.id LIMIT ?2"
            ))
            .bind(workspace_id)
            .bind(limit)
            .fetch_all_as()
            .await?)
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
                let partly = storage.partly_read_files(&workspace, std::slice::from_ref(&file)).await.unwrap();
                assert_eq!(storage.partly_read_files(&workspace, &[]).await.unwrap(), partly);
                assert_eq!(partly.len(), listed);
                assert!(partly.iter().all(|(id, _, said)| *id == file && *said == left_out));
            }
            assert!(storage.files_not_searchable(&workspace, 9).await.unwrap().is_empty());
            storage.db.write("UPDATE artifacts SET indexed_at = NULL WHERE id = ?1").bind(&file).execute().await.unwrap();
            assert_eq!(storage.files_not_searchable(&workspace, 9).await.unwrap()[0].2, None);
            storage.record_index_failure(&file, "It is damaged.", 1).await.unwrap();
            assert_eq!(storage.files_not_searchable(&workspace, 9).await.unwrap()[0].2.as_deref(), Some("It is damaged."));
            let reply = crate::tests_postgres::add_file(storage, &workspace, "reply.eml").await;
            let first = crate::tests_postgres::add_file(storage, &workspace, "first.eml").await;
            for (mail, sent) in [(&reply, 20), (&first, 3)] {
                let thread = Some(repomemo_domain::MailThread { root: "a@b".to_owned(), sent });
                let facts = DocumentFacts { thread, ..Default::default() };
                storage.set_document_facts(mail, Some(&facts)).await.unwrap();
            }
            let thread = storage.mail_thread(&reply).await.unwrap();
            assert_eq!(thread.iter().map(|mail| &mail.artifact_id).collect::<Vec<_>>(), [&first, &reply]);
            assert!(storage.mail_thread(&file).await.unwrap().is_empty());
            assert_eq!(storage.mail_threads(&[file.clone(), first.clone()]).await.unwrap().get(&first).unwrap(), "a@b");
            storage.set_document_facts(&file, None).await.unwrap();
            storage.set_document_facts(&file, None).await.unwrap();
            assert_eq!(storage.get_artifact(&file).await.unwrap().metadata, serde_json::json!({ "kept": true }));
        }
    }
}
