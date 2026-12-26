//! The questions a workspace checks its search with (V0.14.7): each names the file it should find.

use super::*;
use repomemo_domain::SearchCheck;

/// The most questions of one workspace: all of them are searched in one request.
pub const MAX_SEARCH_CHECKS: i64 = 50;

/// The columns of [`StorageEngine::list_search_checks`], in its order.
impl db::FromDbRow for SearchCheck {
    fn from_db_row(row: &db::DbRow) -> Result<Self, sqlx::Error> {
        Ok(Self {
            id: row.get(0)?,
            query: row.get(1)?,
            artifact_id: row.get(2)?,
            artifact_title: row.get(3)?,
            place: row.get(4)?,
            checked_at: row.get(5)?,
        })
    }
}

impl StorageEngine {
    pub async fn list_search_checks(&self, workspace_id: &str) -> Result<Vec<SearchCheck>> {
        Ok(self
            .db
            .read(
                r#"SELECT checks.id, checks.query, checks.artifact_id, artifacts.title, checks.place, checks.checked_at
                   FROM search_checks AS checks JOIN artifacts ON artifacts.id = checks.artifact_id
                   WHERE checks.workspace_id = ?1 ORDER BY checks.created_at, checks.id"#,
            )
            .bind(workspace_id)
            .fetch_all_as()
            .await?)
    }

    pub async fn add_search_check(&self, workspace_id: &str, query: &str, artifact_id: &str) -> Result<()> {
        let kept = self.list_search_checks(workspace_id).await?.len() as i64;
        if kept >= MAX_SEARCH_CHECKS {
            repomemo_domain::bail_conflict!(
                "A workspace keeps at most {MAX_SEARCH_CHECKS} test questions. Remove one first."
            );
        }
        let added = self
            .db
            .write(
                r#"INSERT INTO search_checks (id, workspace_id, artifact_id, query, created_at)
                   SELECT ?1, workspace_id, id, ?2, ?3 FROM artifacts WHERE id = ?4 AND workspace_id = ?5"#,
            )
            .bind(Uuid::new_v4().to_string())
            .bind(query)
            .bind(Utc::now().to_rfc3339())
            .bind(artifact_id)
            .bind(workspace_id)
            .execute()
            .await?;
        if added == 0 {
            repomemo_domain::bail_not_found!("That file was not found in this workspace.");
        }
        Ok(())
    }

    pub async fn delete_search_check(&self, workspace_id: &str, id: &str) -> Result<()> {
        let gone = self
            .db
            .write("DELETE FROM search_checks WHERE id = ?1 AND workspace_id = ?2")
            .bind(id)
            .bind(workspace_id)
            .execute()
            .await?;
        if gone == 0 {
            repomemo_domain::bail_not_found!("That question was not found.");
        }
        Ok(())
    }

    /// Keeps where each question found its file, 0 for one that did not.
    pub async fn record_search_places(&self, places: &[(String, i64)]) -> Result<()> {
        let now = Utc::now().to_rfc3339();
        let mut tx = self.db.begin().await?;
        for (id, place) in places {
            tx.query("UPDATE search_checks SET place = ?2, checked_at = ?3 WHERE id = ?1")
                .bind(id)
                .bind(*place)
                .bind(&now)
                .execute()
                .await?;
        }
        tx.commit().await?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    crate::tests_postgres::on_both! {
        async fn a_test_question_keeps_its_place_and_goes_with_its_file(storage) {
            let (_, workspace, file) = crate::tests_postgres::person_workspace_file(storage, "guide.md").await;
            assert!(storage.add_search_check(&workspace, "How?", "elsewhere").await.is_err());
            storage.add_search_check(&workspace, "How?", &file).await.unwrap();
            storage.add_search_check(&workspace, "Why?", &file).await.unwrap();
            let kept = storage.list_search_checks(&workspace).await.unwrap();
            assert_eq!((kept[0].query.as_str(), kept[0].artifact_title.as_str(), kept[0].place), ("How?", "guide.md", None));
            storage.record_search_places(&[(kept[0].id.clone(), 3)]).await.unwrap();
            assert!(storage.delete_search_check("another", &kept[1].id).await.is_err());
            storage.delete_search_check(&workspace, &kept[1].id).await.unwrap();
            let kept = storage.list_search_checks(&workspace).await.unwrap();
            assert_eq!((kept.len(), kept[0].place, kept[0].checked_at.is_some()), (1, Some(3), true));
            storage.db.write("DELETE FROM artifacts WHERE id = ?1").bind(&file).execute().await.unwrap();
            assert!(storage.list_search_checks(&workspace).await.unwrap().is_empty());
        }
    }
}
