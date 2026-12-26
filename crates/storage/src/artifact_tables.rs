//! The sheets of workbooks kept as tables (V0.14.18).

use super::*;
use repomemo_domain::SheetTable;

impl StorageEngine {
    /// Keeps these tables of a file in place of the ones it had.
    pub async fn replace_artifact_tables(&self, artifact_id: &str, tables: &[SheetTable]) -> Result<()> {
        let mut tx = self.db.begin().await?;
        tx.query("DELETE FROM artifact_tables WHERE artifact_id = ?1")
            .bind(artifact_id)
            .execute()
            .await?;
        for (position, table) in (0_i64..).zip(tables) {
            tx.query(
                "INSERT INTO artifact_tables (artifact_id, position, name, columns_json, rows_json) VALUES (?1, ?2, ?3, ?4, ?5)",
            )
            .bind(artifact_id)
            .bind(position)
            .bind(&table.name)
            .bind(serde_json::to_string(&table.columns)?)
            .bind(serde_json::to_string(&table.rows)?)
            .execute()
            .await?;
        }
        tx.commit().await?;
        Ok(())
    }

    /// The tables of a file with all their rows, in the order of its sheets.
    pub async fn artifact_tables(&self, artifact_id: &str) -> Result<Vec<SheetTable>> {
        let rows = self
            .db
            .read("SELECT name, columns_json, rows_json FROM artifact_tables WHERE artifact_id = ?1 ORDER BY position")
            .bind(artifact_id)
            .fetch_all_as::<(String, String, String)>()
            .await?;
        rows.into_iter()
            .map(|(name, columns, rows)| {
                Ok(SheetTable {
                    name,
                    columns: serde_json::from_str(&columns)?,
                    rows: serde_json::from_str(&rows)?,
                })
            })
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use repomemo_domain::{TableColumn, TableColumnKind};

    crate::tests_postgres::on_both! {
        async fn a_file_keeps_the_tables_of_its_last_reading(storage) {
            let (_, _, file) = crate::tests_postgres::person_workspace_file(storage, "guide.md").await;
            let table = |name: &str| SheetTable {
                name: name.to_owned(),
                columns: vec![TableColumn { name: "Amount".to_owned(), kind: TableColumnKind::Number }],
                rows: vec![vec!["7".to_owned()], vec![]],
            };
            for tables in [vec![table("North"), table("South")], vec![table("West")], vec![]] {
                storage.replace_artifact_tables(&file, &tables).await.unwrap();
                assert_eq!(storage.artifact_tables(&file).await.unwrap(), tables);
            }
        }
    }
}
