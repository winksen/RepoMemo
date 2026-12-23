//! A file's kind and how it got it (V0.11.282): from its extension, from a rule, or from a person.

use super::*;
use repomemo_domain::ArtifactKind;

impl StorageEngine {
    /// A file's kind, the rule that gave it, and the name of the person who chose it.
    pub async fn artifact_kind(&self, artifact_id: &str) -> Result<ArtifactKind> {
        let (kind, rule, set_by) = self
            .db
            .read(
                "SELECT artifacts.type, artifacts.kind_rule, users.display_name FROM artifacts \
             LEFT JOIN users ON users.id = artifacts.kind_set_by WHERE artifacts.id = ?1",
            )
            .bind(artifact_id)
            .fetch_one_as::<(String, Option<String>, Option<String>)>()
            .await?;
        let artifact_type = artifact_type_from_db(&kind);
        Ok(ArtifactKind {
            changeable: matches!(
                artifact_type,
                ArtifactType::File
                    | ArtifactType::MarkdownDoc
                    | ArtifactType::CodeFile
                    | ArtifactType::Decision
                    | ArtifactType::Runbook
                    | ArtifactType::Incident
                    | ArtifactType::ApiSpec
            ),
            artifact_type,
            rule,
            set_by,
        })
    }

    /// What the rules say of a file, written after it is read. A file a person chose a kind for is left alone, as is one
    /// that came with a kind of its own. When no rule holds any more, the file goes back to `plain`.
    pub async fn apply_kind_rule(
        &self,
        artifact_id: &str,
        found: Option<(ArtifactType, &str)>,
        plain: &ArtifactType,
    ) -> Result<()> {
        let changed = match found {
            Some((kind, rule)) => self
                .db
                .write(
                    "UPDATE artifacts SET type = ?2, kind_rule = ?3 WHERE id = ?1 AND kind_set_by IS NULL \
                 AND (kind_rule IS NOT NULL OR type IN ('file', 'markdown_doc', 'code_file'))",
                )
                .bind(artifact_id)
                .bind(artifact_type_to_db(&kind))
                .bind(rule),
            None => self
                .db
                .write(
                    "UPDATE artifacts SET type = ?2, kind_rule = NULL \
                 WHERE id = ?1 AND kind_set_by IS NULL AND kind_rule IS NOT NULL",
                )
                .bind(artifact_id)
                .bind(artifact_type_to_db(plain)),
        }
        .execute()
        .await?;
        if changed > 0 {
            self.refresh_search_context(&[artifact_id.to_owned()]).await?;
        }
        Ok(())
    }

    /// A person's choice of kind. No rule changes it afterwards.
    pub async fn set_artifact_kind(&self, artifact_id: &str, kind: &ArtifactType, user_id: &str) -> Result<()> {
        self.db
            .write("UPDATE artifacts SET type = ?2, kind_rule = NULL, kind_set_by = ?3 WHERE id = ?1")
            .bind(artifact_id)
            .bind(artifact_type_to_db(kind))
            .bind(user_id)
            .execute()
            .await?;
        self.refresh_search_context(&[artifact_id.to_owned()]).await
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    crate::tests_postgres::on_both! {
        async fn a_kind_comes_from_the_extension_a_rule_or_a_person(storage) {
            let (user, _, file) = crate::tests_postgres::person_workspace_file(storage, "guide.md").await;
            let plain = ArtifactType::MarkdownDoc;
            let runbook = || Some((ArtifactType::Runbook, "folder"));

            storage.apply_kind_rule(&file, runbook(), &plain).await.unwrap();
            let kind = storage.artifact_kind(&file).await.unwrap();
            assert_eq!((kind.artifact_type, kind.rule.as_deref()), (ArtifactType::Runbook, Some("folder")));

            // No rule holds any more: back to what the extension says.
            storage.apply_kind_rule(&file, None, &plain).await.unwrap();
            let kind = storage.artifact_kind(&file).await.unwrap();
            assert_eq!((kind.artifact_type, kind.rule), (ArtifactType::MarkdownDoc, None));

            // A person's choice outlives the rules.
            storage.set_artifact_kind(&file, &ArtifactType::Decision, &user).await.unwrap();
            storage.apply_kind_rule(&file, runbook(), &plain).await.unwrap();
            let kind = storage.artifact_kind(&file).await.unwrap();
            assert_eq!((kind.artifact_type, kind.set_by.as_deref()), (ArtifactType::Decision, Some("Me")));
        }
    }
}
