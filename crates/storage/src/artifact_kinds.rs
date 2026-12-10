//! A file's kind and how it got it (V0.11.282): from its extension, from a rule, or from a person.

use super::*;
use repomemo_domain::ArtifactKind;

impl StorageEngine {
    /// A file's kind, the rule that gave it, and the name of the person who chose it.
    pub async fn artifact_kind(&self, artifact_id: &str) -> Result<ArtifactKind> {
        let (kind, rule, set_by) = sqlx::query_as::<_, (String, Option<String>, Option<String>)>(
            "SELECT artifacts.type, artifacts.kind_rule, users.display_name FROM artifacts \
             LEFT JOIN users ON users.id = artifacts.kind_set_by WHERE artifacts.id = ?1",
        )
        .bind(artifact_id)
        .fetch_one(self.reader())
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
        let query = match found {
            Some((kind, rule)) => sqlx::query(
                "UPDATE artifacts SET type = ?2, kind_rule = ?3 WHERE id = ?1 AND kind_set_by IS NULL \
                 AND (kind_rule IS NOT NULL OR type IN ('file', 'markdown_doc', 'code_file'))",
            )
            .bind(artifact_id)
            .bind(artifact_type_to_db(&kind))
            .bind(rule.to_owned()),
            None => sqlx::query(
                "UPDATE artifacts SET type = ?2, kind_rule = NULL \
                 WHERE id = ?1 AND kind_set_by IS NULL AND kind_rule IS NOT NULL",
            )
            .bind(artifact_id)
            .bind(artifact_type_to_db(plain)),
        };
        if query.execute(self.db.writer()).await?.rows_affected() > 0 {
            self.refresh_search_context(&[artifact_id.to_owned()]).await?;
        }
        Ok(())
    }

    /// A person's choice of kind. No rule changes it afterwards.
    pub async fn set_artifact_kind(&self, artifact_id: &str, kind: &ArtifactType, user_id: &str) -> Result<()> {
        sqlx::query("UPDATE artifacts SET type = ?2, kind_rule = NULL, kind_set_by = ?3 WHERE id = ?1")
            .bind(artifact_id)
            .bind(artifact_type_to_db(kind))
            .bind(user_id)
            .execute(self.db.writer())
            .await?;
        self.refresh_search_context(&[artifact_id.to_owned()]).await
    }
}
