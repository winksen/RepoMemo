//! What administrators put first for a search (V0.14.99).

use super::*;
use repomemo_domain::SearchPin;

/// The most pinned results of one workspace.
pub const MAX_SEARCH_PINS: i64 = 200;

/// A query as pins are looked up: capitals and spaces make no difference.
fn as_kept(query: &str) -> String {
    query.to_lowercase().split_whitespace().collect::<Vec<_>>().join(" ")
}

impl db::FromDbRow for SearchPin {
    fn from_db_row(row: &db::DbRow) -> Result<Self, sqlx::Error> {
        Ok(Self {
            id: row.get(0)?,
            query: row.get(1)?,
            artifact_id: row.get(2)?,
            memory_card_id: row.get(3)?,
            title: row.get(4)?,
            opened: row.get(5)?,
        })
    }
}

impl StorageEngine {
    /// The pinned results of a workspace, or of one query.
    pub async fn list_search_pins(&self, workspace_id: &str, query: Option<&str>) -> Result<Vec<SearchPin>> {
        Ok(self
            .db
            .read(format!(
                "SELECT pins.id, pins.query, pins.artifact_id, pins.memory_card_id, \
                 COALESCE(artifacts.title, memory_cards.title), pins.opened \
                 FROM search_pins AS pins LEFT JOIN artifacts ON artifacts.id = pins.artifact_id \
                 LEFT JOIN memory_cards ON memory_cards.id = pins.memory_card_id \
                 WHERE pins.workspace_id = ?1 AND (?2 = '' OR pins.query = ?2) \
                 AND (artifacts.id IS NULL OR {NOT_QUARANTINED}) ORDER BY pins.query, pins.created_at, pins.id"
            ))
            .bind(workspace_id)
            .bind(query.map(as_kept).unwrap_or_default())
            .fetch_all_as()
            .await?)
    }

    /// Pins a file or, with `is_card`, a memory card of the workspace.
    pub async fn add_search_pin(&self, workspace_id: &str, query: &str, target: &str, is_card: bool) -> Result<()> {
        let kept = self.list_search_pins(workspace_id, None).await?;
        if kept.len() as i64 >= MAX_SEARCH_PINS {
            repomemo_domain::bail_conflict!("A workspace pins at most {MAX_SEARCH_PINS} results. Remove one first.");
        }
        let query = as_kept(query);
        let same = |pin: &SearchPin| pin.artifact_id.as_deref().or(pin.memory_card_id.as_deref()) == Some(target);
        if kept.iter().any(|pin| pin.query == query && same(pin)) {
            return Ok(());
        }
        let (table, column) = if is_card {
            ("memory_cards", "memory_card_id")
        } else {
            ("artifacts", "artifact_id")
        };
        let added = self
            .db
            .write(format!(
                "INSERT INTO search_pins (id, workspace_id, {column}, query, created_at) \
                 SELECT ?1, workspace_id, id, ?2, ?3 FROM {table} WHERE id = ?4 AND workspace_id = ?5"
            ))
            .bind(Uuid::new_v4().to_string())
            .bind(query)
            .bind(Utc::now().to_rfc3339())
            .bind(target)
            .bind(workspace_id)
            .execute()
            .await?;
        if added == 0 {
            repomemo_domain::bail_not_found!("That result was not found in this workspace.");
        }
        Ok(())
    }

    pub async fn delete_search_pin(&self, workspace_id: &str, id: &str) -> Result<()> {
        self.change_search_pin(
            "DELETE FROM search_pins WHERE id = ?1 AND workspace_id = ?2",
            workspace_id,
            id,
        )
        .await
    }

    /// Counts that a pinned result was opened from a search.
    pub async fn count_search_pin(&self, workspace_id: &str, id: &str) -> Result<()> {
        let count = "UPDATE search_pins SET opened = opened + 1 WHERE id = ?1 AND workspace_id = ?2";
        self.change_search_pin(count, workspace_id, id).await
    }

    async fn change_search_pin(&self, change: &'static str, workspace_id: &str, id: &str) -> Result<()> {
        if self.db.write(change).bind(id).bind(workspace_id).execute().await? == 0 {
            repomemo_domain::bail_not_found!("That pinned result was not found.");
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    crate::tests_postgres::on_both! {
        async fn a_pinned_result_is_found_by_its_query_and_goes_with_its_file(storage) {
            let (_, workspace, file) = crate::tests_postgres::person_workspace_file(storage, "guide.md").await;
            let card = storage.create_memory_card(&workspace, "Card", "Text.", "user", None, &[]).await.unwrap();
            assert!(storage.add_search_pin(&workspace, "Deploy", "elsewhere", false).await.is_err());
            storage.add_search_pin(&workspace, "How to  Deploy", &file, false).await.unwrap();
            storage.add_search_pin(&workspace, "how to deploy", &file, false).await.unwrap();
            storage.add_search_pin(&workspace, "how to deploy", &card.id, true).await.unwrap();
            let pins = storage.list_search_pins(&workspace, Some("HOW to deploy ")).await.unwrap();
            assert_eq!(pins.iter().map(|pin| pin.title.as_str()).collect::<Vec<_>>(), ["guide.md", "Card"]);
            storage.count_search_pin(&workspace, &pins[0].id).await.unwrap();
            assert!(storage.count_search_pin("another", &pins[0].id).await.is_err());
            assert_eq!(storage.list_search_pins(&workspace, None).await.unwrap()[0].opened, 1);
            storage.db.write("DELETE FROM artifacts WHERE id = ?1").bind(&file).execute().await.unwrap();
            storage.delete_search_pin(&workspace, &pins[1].id).await.unwrap();
            assert!(storage.list_search_pins(&workspace, None).await.unwrap().is_empty());
        }
    }
}
