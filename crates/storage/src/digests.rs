//! What each file says in a few sentences (V0.14.109).

use super::*;
use repomemo_domain::FileDigest;
use std::collections::HashSet;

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

    pub async fn digested_artifact_ids(&self, workspace_id: &str) -> Result<HashSet<String>> {
        let ids = self
            .db
            .read(
                "SELECT made.artifact_id FROM artifact_digests AS made \
                 JOIN artifacts ON artifacts.id = made.artifact_id WHERE artifacts.workspace_id = ?1",
            )
            .bind(workspace_id)
            .scalar_all::<String>()
            .await?;
        Ok(ids.into_iter().collect())
    }

    /// Files whose reading says something was left out (V0.14.16).
    pub async fn partly_read_artifact_ids(&self, workspace_id: &str) -> Result<HashSet<String>> {
        let document = dialect::json_text(self.db.backend(), "metadata_json", "$.document");
        let ids = self
            .db
            .read(format!(
                "SELECT id FROM artifacts WHERE workspace_id = ?1 \
                 AND ({document} LIKE '%\"left_out\":[\"%' OR {document} LIKE '%\"left_out\": [\"%')"
            ))
            .bind(workspace_id)
            .scalar_all::<String>()
            .await?;
        Ok(ids.into_iter().collect())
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

/// A folder whose files have digests: its name, and what they say.
pub struct DigestedFolder {
    pub id: String,
    pub name: String,
    pub files: Vec<(String, String)>,
    /// Tells this set of digests from another.
    pub made_of: String,
}

impl StorageEngine {
    /// The folders to describe: those with `least` described files of their own and no description made of just these.
    pub async fn undigested_folders(&self, workspace_id: &str, least: usize) -> Result<Vec<DigestedFolder>> {
        let rows = self
            .db
            .read(
                "SELECT folders.id, folders.name, artifacts.title, digests.summary, digests.made_at, \
                 COALESCE(made.made_of, '') FROM artifact_digests AS digests \
                 JOIN artifacts ON artifacts.id = digests.artifact_id AND artifacts.content_hash = digests.content_hash \
                 JOIN folders ON folders.id = artifacts.folder_id \
                 LEFT JOIN folder_digests AS made ON made.folder_id = folders.id \
                 WHERE artifacts.workspace_id = ?1 AND digests.summary <> '' \
                 ORDER BY folders.id, artifacts.title, artifacts.id",
            )
            .bind(workspace_id)
            .fetch_all_as::<(String, String, String, String, String, String)>()
            .await?;
        let mut folders: Vec<(DigestedFolder, String)> = Vec::new();
        for (id, name, title, summary, made_at, before) in rows {
            if folders.last().is_none_or(|(folder, _)| folder.id != id) {
                let folder = DigestedFolder {
                    id,
                    name,
                    files: Vec::new(),
                    made_of: String::new(),
                };
                folders.push((folder, before));
            }
            if let Some((folder, _)) = folders.last_mut() {
                folder.made_of += &format!("{title}\n{made_at}\n");
                folder.files.push((title, summary));
            }
        }
        for (folder, _) in &mut folders {
            folder.made_of = Self::content_hash(folder.made_of.as_bytes());
        }
        folders.retain(|(folder, before)| folder.files.len() >= least && folder.made_of != *before);
        Ok(folders.into_iter().map(|(folder, _)| folder).collect())
    }

    /// The names that two files or more are about, those of the most files first (V0.14.113). A name in the glossary stands
    /// for its other names.
    pub async fn names_in_files(&self, workspace_id: &str) -> Result<Vec<repomemo_domain::NameInFiles>> {
        const MOST: usize = 200;
        let rows = self
            .db
            .read(
                "SELECT made.key_terms, artifacts.id, artifacts.title, artifacts.type FROM artifact_digests AS made \
                 JOIN artifacts ON artifacts.id = made.artifact_id AND artifacts.content_hash = made.content_hash \
                 WHERE artifacts.workspace_id = ?1 \
                 ORDER BY CASE WHEN artifacts.type = 'decision' THEN 0 ELSE 1 END, artifacts.title, artifacts.id",
            )
            .bind(workspace_id)
            .fetch_all_as::<(String, String, String, String)>()
            .await?;
        let mut known: HashMap<String, String> = HashMap::new();
        for term in self.list_glossary(workspace_id, true).await? {
            for other in std::iter::once(&term.term).chain(&term.synonyms) {
                known.insert(other.to_lowercase(), term.term.clone());
            }
        }
        let mut names: std::collections::BTreeMap<String, repomemo_domain::NameInFiles> = Default::default();
        for (terms, artifact_id, title, artifact_type) in rows {
            for term in serde_json::from_str::<Vec<String>>(&terms).unwrap_or_default() {
                let name = known.get(&term.to_lowercase()).cloned().unwrap_or(term);
                let found = names
                    .entry(name.to_lowercase())
                    .or_insert_with(|| repomemo_domain::NameInFiles {
                        name,
                        files: Vec::new(),
                    });
                if found.files.last().is_none_or(|file| file.artifact_id != artifact_id) {
                    found.files.push(repomemo_domain::NamedFile {
                        artifact_id: artifact_id.clone(),
                        title: title.clone(),
                        artifact_type: artifact_type.clone(),
                    });
                }
            }
        }
        let mut names: Vec<_> = names.into_values().filter(|name| name.files.len() > 1).collect();
        names.sort_by_key(|name| std::cmp::Reverse(name.files.len()));
        names.truncate(MOST);
        Ok(names)
    }

    pub async fn keep_folder_digest(&self, folder: &DigestedFolder, summary: &str, model: &str) -> Result<()> {
        self.db
            .write(
                "INSERT INTO folder_digests (folder_id, made_of, summary, model, made_at) VALUES (?1, ?2, ?3, ?4, ?5) \
                 ON CONFLICT(folder_id) DO UPDATE SET made_of = excluded.made_of, summary = excluded.summary, \
                 model = excluded.model, made_at = excluded.made_at",
            )
            .bind(&folder.id)
            .bind(&folder.made_of)
            .bind(summary)
            .bind(model)
            .bind(Utc::now().to_rfc3339())
            .execute()
            .await?;
        Ok(())
    }

    /// What a folder of the workspace holds, when it was described.
    pub async fn folder_digest(&self, workspace_id: &str, folder_id: &str) -> Result<Option<FileDigest>> {
        let found = self
            .db
            .read(
                "SELECT made.summary, made.model, made.made_at FROM folder_digests AS made \
                 JOIN folders ON folders.id = made.folder_id \
                 WHERE made.folder_id = ?1 AND folders.workspace_id = ?2 AND made.summary <> ''",
            )
            .bind(folder_id)
            .bind(workspace_id)
            .fetch_optional_as::<(String, String, String)>()
            .await?;
        Ok(found.map(|(summary, model, made_at)| FileDigest {
            summary,
            model,
            made_at,
            ..Default::default()
        }))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tests_postgres::{add_passage, on_both, person_workspace_file};

    on_both! {
        async fn a_name_lists_the_files_about_it(storage) {
            let (_, workspace, first) = person_workspace_file(storage, "guide.md").await;
            let second = crate::tests_postgres::add_file(storage, &workspace, "plan.md").await;
            storage.create_glossary_term(&workspace, "Harbour", &["Port".to_owned()], "", &[], true, None).await.unwrap();
            for (file, terms) in [(&first, ["port", "crane"]), (&second, ["harbour", "winch"])] {
                let digest = FileDigest {
                    summary: "Says something.".into(),
                    key_terms: terms.map(str::to_owned).to_vec(),
                    ..Default::default()
                };
                let hash = storage.get_artifact_summary(file).await.unwrap().content_hash;
                storage.keep_digest(file, &hash, &digest).await.unwrap();
            }
            let names = storage.names_in_files(&workspace).await.unwrap();
            assert_eq!(names.iter().map(|name| (name.name.as_str(), name.files.len())).collect::<Vec<_>>(), [("Harbour", 2)]);
        }
    }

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
            let folder = storage.create_folder(&workspace, None, "Port", None).await.unwrap().id;
            storage.move_artifact_to_folder(&file, Some(&folder)).await.unwrap();
            assert!(storage.undigested_folders(&workspace, 2).await.unwrap().is_empty());
            let waiting = storage.undigested_folders(&workspace, 1).await.unwrap().remove(0);
            assert_eq!((waiting.name.as_str(), waiting.files.len()), ("Port", 1));
            storage.keep_folder_digest(&waiting, "The port.", "m").await.unwrap();
            assert!(storage.undigested_folders(&workspace, 1).await.unwrap().is_empty());
            assert_eq!(storage.folder_digest(&workspace, &folder).await.unwrap().unwrap().summary, "The port.");
            assert!(storage.folder_digest("elsewhere", &folder).await.unwrap().is_none());
            storage.keep_digest(&file, "what it said before", &digest).await.unwrap();
            assert!(storage.file_digest(&file).await.unwrap().is_none());
            assert!(storage.search_chunks(&asked, "\"when\"").await.unwrap().is_empty());
            assert_eq!(storage.undigested_files(&workspace).await.unwrap().len(), 1);
        }
    }
}
