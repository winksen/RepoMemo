//! The words a file is found by besides its text (V0.11.284): its title, the words of its path and folders, and its kind.
//! They are kept on each of its passages, where the keyword index reads them.

use super::*;

/// `payments/docs/retry-policy.md` is `payments docs retry policy md`: every part a word of its own.
fn context_of(title: &str, path: &str, folders: &str, kind: &str) -> String {
    // Only a kind that tells a file apart is a word worth finding it by.
    let kind = match kind {
        "decision" | "runbook" | "incident" | "note" | "image" | "issue" | "repository" => kind,
        "pr" => "pull request",
        "api_spec" => "api spec",
        _ => "",
    };
    [title, path, folders, kind]
        .iter()
        .flat_map(|part| part.split(|character: char| !character.is_alphanumeric()))
        .filter(|word| !word.is_empty())
        .collect::<Vec<_>>()
        .join(" ")
}

impl StorageEngine {
    /// Writes the context of every passage of these files again, after a file is read, renamed, moved or given another
    /// kind. The keyword index follows by its triggers.
    pub async fn refresh_search_context(&self, artifact_ids: &[String]) -> Result<()> {
        for artifact_id in artifact_ids {
            let found = sqlx::query_as::<_, (String, String, String, Option<String>)>(
                r#"
                WITH RECURSIVE above(id, parent_id, name) AS (
                  SELECT folders.id, folders.parent_id, folders.name
                  FROM folders JOIN artifacts ON artifacts.folder_id = folders.id
                  WHERE artifacts.id = ?1
                  UNION ALL
                  SELECT folders.id, folders.parent_id, folders.name
                  FROM folders JOIN above ON folders.id = above.parent_id
                )
                SELECT title, path, type, (SELECT group_concat(name, ' ') FROM above) FROM artifacts WHERE id = ?1
                "#,
            )
            .bind(artifact_id)
            .fetch_optional(self.reader())
            .await?;
            let Some((title, path, kind, folders)) = found else {
                continue;
            };
            // Each passage adds the words of its own identifiers (V0.11.285).
            sqlx::query(
                "UPDATE chunks SET context = ?2 || COALESCE(' ' || json_extract(metadata_json, '$.identifiers'), '') \
                 WHERE artifact_id = ?1 \
                 AND context IS NOT ?2 || COALESCE(' ' || json_extract(metadata_json, '$.identifiers'), '')",
            )
            .bind(artifact_id)
            .bind(context_of(&title, &path, folders.as_deref().unwrap_or_default(), &kind))
            .execute(self.db.writer())
            .await?;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::context_of;

    #[test]
    fn a_context_is_the_words_of_the_title_path_folders_and_kind() {
        assert_eq!(
            context_of("Retry policy", "payments/docs/retry-policy.md", "Runbooks", "runbook"),
            "Retry policy payments docs retry policy md Runbooks runbook"
        );
        assert_eq!(context_of("a.rs", "a.rs", "", "code_file"), "a rs a rs");
    }
}
