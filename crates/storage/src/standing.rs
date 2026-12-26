//! What a workspace says of its files, for ranking (V0.14.93).

use super::*;

#[derive(Debug, Clone, Default, PartialEq)]
pub struct Standing {
    /// Approved memory cards that cite the file or one of its passages.
    pub cited: i64,
    /// Other files that link to it.
    pub linked: i64,
    pub status: Option<String>,
    pub superseded_by: Option<String>,
}

impl StorageEngine {
    /// The standing of files, each given by its id, its path and its title.
    pub async fn standings(
        &self,
        workspace_id: &str,
        files: &[(String, String, String)],
    ) -> Result<HashMap<String, Standing>> {
        let mut standings: HashMap<String, Standing> = HashMap::new();
        if files.is_empty() {
            return Ok(standings);
        }
        let states = self.workspace_lifecycle_states(workspace_id).await?;
        let cited = self
            .db
            .read(
                r#"SELECT COALESCE(chunks.artifact_id, links.to_id), COUNT(DISTINCT links.from_id)
               FROM links LEFT JOIN chunks ON links.to_type = 'chunk' AND chunks.id = links.to_id
               WHERE links.workspace_id = ?1 AND links.from_type = 'memory_card' AND links.to_type IN ('artifact', 'chunk')
                 AND EXISTS (SELECT 1 FROM memory_card_approvals AS decided
                   WHERE decided.card_id = links.from_id AND decided.decision = 'approved'
                     AND decided.id = (SELECT MAX(id) FROM memory_card_approvals WHERE card_id = links.from_id)
                     AND decided.revision = (SELECT MAX(revision) FROM memory_card_revisions WHERE card_id = links.from_id))
               GROUP BY COALESCE(chunks.artifact_id, links.to_id)"#,
            )
            .bind(workspace_id)
            .fetch_all_as::<(String, i64)>()
            .await?;
        let cited: HashMap<String, i64> = cited.into_iter().collect();
        // The ways a link names a file, as `artifact_links` keeps them.
        let names = |(id, path, title): &(String, String, String)| {
            let title = title.to_lowercase();
            let short = title.replace(".md", "");
            [
                ("id", id.clone()),
                ("path", path.to_lowercase()),
                ("name", title),
                ("name", short),
            ]
        };
        let targets: std::collections::BTreeSet<String> =
            files.iter().flat_map(names).map(|(_, target)| target).collect();
        let mut query = db::Statement::new(
            "SELECT kind, target, COUNT(DISTINCT from_artifact_id) FROM artifact_links WHERE workspace_id = ",
        );
        query.push_bind(workspace_id);
        query.push(" AND kind IN ('id', 'path', 'name') AND target IN ");
        query.push_list(targets.iter());
        query.push(" GROUP BY kind, target");
        let linked = self
            .db
            .read_statement(query)
            .fetch_all_as::<(String, String, i64)>()
            .await?;
        let linked: HashMap<(String, String), i64> = linked
            .into_iter()
            .map(|(kind, target, count)| ((kind, target), count))
            .collect();
        for file in files {
            let (status, superseded_by) = states
                .get(&file.0)
                .map_or((None, None), |(status, newer)| (Some(status.clone()), newer.clone()));
            let mut ways = names(file).to_vec();
            ways.dedup();
            let ways = ways
                .into_iter()
                .filter_map(|(kind, target)| linked.get(&(kind.to_owned(), target)));
            standings.insert(
                file.0.clone(),
                Standing {
                    cited: cited.get(&file.0).copied().unwrap_or(0),
                    linked: ways.sum(),
                    status,
                    superseded_by,
                },
            );
        }
        Ok(standings)
    }
}

#[cfg(test)]
mod tests {
    use super::Standing;

    crate::tests_postgres::on_both! {
        async fn a_file_stands_by_its_citations_and_links(storage) {
            let (person, workspace, file) = crate::tests_postgres::person_workspace_file(storage, "Guide.md").await;
            let asked = [(file.clone(), "Docs/Guide.md".to_owned(), "Guide.md".to_owned())];
            let stands = storage.standings(&workspace, &asked).await.unwrap();
            assert_eq!(stands[&file], Standing::default());
            let citation = repomemo_domain::Citation {
                artifact_id: file.clone(),
                chunk_id: None,
                title: "Guide.md".into(),
                path: "Guide.md".into(),
                start_line: None,
                end_line: None,
                confidence: None,
                commit: None,
                last_author: None,
                last_changed_at: None,
                locator: None,
            };
            let card = storage.create_memory_card(&workspace, "Card", "Text.", "user", None, &[citation]).await.unwrap();
            assert_eq!(storage.standings(&workspace, &asked).await.unwrap()[&file].cited, 0);
            storage.record_memory_approval(&card.id, 1, "approved", &person, "").await.unwrap();
            storage.replace_artifact_links(&workspace, &file, &[("name", "guide"), ("path", "elsewhere")]).await.unwrap();
            let stands = storage.standings(&workspace, &asked).await.unwrap();
            assert_eq!((stands[&file].cited, stands[&file].linked), (1, 1));
        }
    }
}
