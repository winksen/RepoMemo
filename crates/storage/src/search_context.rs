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

/// What the settings of a workspace call a language found in its files, before its two letters. One setting for each, so that two
/// files read at once do not undo each other.
const FOUND: &str = "files_in_";
/// The most languages one search asks in.
const MAX_LANGUAGES: usize = 5;
/// The language a workspace writes in, among its settings: two letters.
pub const WORKSPACE_LANGUAGE: &str = "search_language";

impl StorageEngine {
    /// The languages whose word endings a search in this workspace knows (V0.14.74): the one it chose, English until it does, and
    /// those of its files.
    pub async fn word_languages(&self, workspace_id: &str) -> Result<Vec<String>> {
        let settings = self.workspace_settings(workspace_id).await.unwrap_or_default();
        let mut languages = vec![settings[WORKSPACE_LANGUAGE].as_str().unwrap_or("en").to_owned()];
        let keys = settings.as_object().into_iter().flat_map(|settings| settings.keys());
        for language in keys.filter_map(|key| key.strip_prefix(FOUND)) {
            if languages.len() < MAX_LANGUAGES && languages[0] != language {
                languages.push(language.to_owned());
            }
        }
        Ok(languages)
    }

    /// Remembers that a file of the workspace is written in this language.
    pub async fn remember_language(&self, workspace_id: &str, language: &str) -> Result<()> {
        if !self
            .word_languages(workspace_id)
            .await?
            .iter()
            .any(|known| known == language)
        {
            self.set_workspace_setting(workspace_id, &format!("{FOUND}{language}"), Value::Bool(true))
                .await?;
        }
        Ok(())
    }

    /// Writes the context of every passage of these files again, after a file is read, renamed, moved or given another
    /// kind. The keyword index follows by its triggers.
    pub async fn refresh_search_context(&self, artifact_ids: &[String]) -> Result<()> {
        let backend = self.db.backend();
        let names = match backend {
            dialect::Backend::Sqlite => "group_concat(name, ' ')",
            dialect::Backend::Postgres => "string_agg(name, ' ')",
        };
        // Each passage adds the words of its own identifiers (V0.11.285).
        let identifiers = dialect::json_text(backend, "metadata_json", "$.identifiers");
        for artifact_id in artifact_ids {
            let found = self
                .db
                .read(format!(
                    r#"
                WITH RECURSIVE above(id, parent_id, name) AS (
                  SELECT folders.id, folders.parent_id, folders.name
                  FROM folders JOIN artifacts ON artifacts.folder_id = folders.id
                  WHERE artifacts.id = ?1
                  UNION ALL
                  SELECT folders.id, folders.parent_id, folders.name
                  FROM folders JOIN above ON folders.id = above.parent_id
                )
                SELECT title, path, type, (SELECT {names} FROM above) FROM artifacts WHERE id = ?1
                "#
                ))
                .bind(artifact_id)
                .fetch_optional_as::<(String, String, String, Option<String>)>()
                .await?;
            let Some((title, path, kind, folders)) = found else {
                continue;
            };
            self.db
                .write(format!(
                    "UPDATE chunks SET context = ?2 || COALESCE(' ' || {identifiers}, '') \
                 WHERE artifact_id = ?1 AND context IS DISTINCT FROM ?2 || COALESCE(' ' || {identifiers}, '')"
                ))
                .bind(artifact_id)
                .bind(context_of(&title, &path, folders.as_deref().unwrap_or_default(), &kind))
                .execute()
                .await?;
            // Its first passage is also found by what the file says in short and the questions it answers (V0.14.110).
            if let Some(digest) = self.file_digest(artifact_id).await? {
                let digest = format!(
                    "{} {} {}",
                    digest.summary,
                    digest.key_terms.join(" "),
                    digest.questions.join(" ")
                );
                self.db
                    .write(
                        "UPDATE chunks SET context = context || ' ' || ?2 WHERE id = \
                         (SELECT id FROM chunks WHERE artifact_id = ?1 ORDER BY chunk_index, id LIMIT 1)",
                    )
                    .bind(artifact_id)
                    .bind(context_of(&digest, "", "", ""))
                    .execute()
                    .await?;
            }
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
