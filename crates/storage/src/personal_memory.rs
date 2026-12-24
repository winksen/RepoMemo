//! What CAIRN remembers about one person (V0.9.51). Personal: only the person's own runs read it, the person edits it in their
//! profile, anonymizing the account removes it, and workspace archives never contain it.

use repomemo_domain::{PersonalMemory, PersonalMemoryEntry};

use super::*;

/// The most entries a person has.
pub const PERSONAL_MEMORY_ENTRIES: usize = 40;
/// The most characters of an entry.
pub const PERSONAL_MEMORY_CHARS: usize = repomemo_domain::limits::PERSONAL_MEMORY_CHARS;

/// What an entry may say: one line of text, not empty and within the bound.
fn clean_entry(text: &str) -> Result<String> {
    let text = text.split_whitespace().collect::<Vec<_>>().join(" ");
    if text.is_empty() {
        repomemo_domain::bail_invalid!("Write what CAIRN should remember.");
    }
    if text.chars().count() > PERSONAL_MEMORY_CHARS {
        repomemo_domain::bail_invalid!("An entry is at most {PERSONAL_MEMORY_CHARS} characters.");
    }
    Ok(text)
}

fn entry_from(row: &db::DbRow) -> Result<PersonalMemoryEntry, sqlx::Error> {
    Ok(PersonalMemoryEntry {
        id: row.get(0)?,
        workspace_id: row.get(1)?,
        text: row.get(2)?,
        created_at: row.get(3)?,
        updated_at: row.get(4)?,
    })
}

impl StorageEngine {
    /// A person's entries, newest first, and whether the memory is on.
    pub async fn personal_memory(&self, user_id: &str) -> Result<PersonalMemory> {
        let rows = self
            .db
            .read("SELECT id, workspace_id, text, created_at, updated_at FROM agent_personal_memory WHERE user_id = ?1 ORDER BY updated_at DESC, id")
            .bind(user_id)
            .fetch_all()
            .await?;
        let enabled = self
            .db
            .read("SELECT enabled FROM agent_personal_memory_settings WHERE user_id = ?1")
            .bind(user_id)
            .scalar_optional::<bool>()
            .await?;
        Ok(PersonalMemory {
            enabled: enabled.unwrap_or(true),
            entries: rows.iter().map(entry_from).collect::<Result<_, _>>()?,
        })
    }

    /// Adds an entry: at most 40 a person and 280 characters each. `workspace_id` limits it to one workspace; none means everywhere.
    pub async fn add_personal_memory(
        &self,
        user_id: &str,
        workspace_id: Option<&str>,
        text: &str,
        source_turn_id: Option<&str>,
    ) -> Result<PersonalMemoryEntry> {
        let text = clean_entry(text)?;
        let cap = self.personal_memory_cap(user_id).await?;
        let mut tx = self.db.begin().await?;
        tx.lock("users", user_id).await?;
        let count = tx
            .query("SELECT COUNT(*) FROM agent_personal_memory WHERE user_id = ?1")
            .bind(user_id)
            .scalar::<i64>()
            .await?;
        if count as usize >= cap {
            repomemo_domain::bail_conflict!(
                "CAIRN remembers at most {cap} things about you. Delete one in your profile first."
            );
        }
        let duplicate = tx
            .query("SELECT COUNT(*) FROM agent_personal_memory WHERE user_id = ?1 AND lower(text) = lower(?2)")
            .bind(user_id)
            .bind(&text)
            .scalar::<i64>()
            .await?;
        if duplicate > 0 {
            repomemo_domain::bail_conflict!("CAIRN already remembers that about you.");
        }
        let id = Uuid::new_v4().to_string();
        let now = Utc::now().to_rfc3339();
        tx.query(
            "INSERT INTO agent_personal_memory (id, user_id, workspace_id, text, source_turn_id, created_at, updated_at) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?6)",
        )
        .bind(&id)
        .bind(user_id)
        .bind(workspace_id)
        .bind(&text)
        .bind(source_turn_id)
        .bind(&now)
        .execute()
        .await?;
        tx.commit().await?;
        Ok(PersonalMemoryEntry {
            id,
            workspace_id: workspace_id.map(str::to_owned),
            text,
            created_at: now.clone(),
            updated_at: now,
        })
    }

    /// Rewrites one of the person's entries.
    pub async fn update_personal_memory(&self, user_id: &str, entry_id: &str, text: &str) -> Result<()> {
        let text = clean_entry(text)?;
        let changed = self
            .db
            .write("UPDATE agent_personal_memory SET text = ?3, updated_at = ?4 WHERE id = ?1 AND user_id = ?2")
            .bind(entry_id)
            .bind(user_id)
            .bind(text)
            .bind(Utc::now().to_rfc3339())
            .execute()
            .await?;
        if changed == 0 {
            repomemo_domain::bail_not_found!("That entry was not found.");
        }
        Ok(())
    }

    /// Deletes one of the person's entries.
    pub async fn delete_personal_memory(&self, user_id: &str, entry_id: &str) -> Result<()> {
        let changed = self
            .db
            .write("DELETE FROM agent_personal_memory WHERE id = ?1 AND user_id = ?2")
            .bind(entry_id)
            .bind(user_id)
            .execute()
            .await?;
        if changed == 0 {
            repomemo_domain::bail_not_found!("That entry was not found.");
        }
        Ok(())
    }

    /// Deletes everything CAIRN remembers about the person, and says how many entries went.
    pub async fn delete_all_personal_memory(&self, user_id: &str) -> Result<u64> {
        Ok(self
            .db
            .write("DELETE FROM agent_personal_memory WHERE user_id = ?1")
            .bind(user_id)
            .execute()
            .await?)
    }

    /// Turns the person's memory on or off. Off, it is neither read into their runs nor added to.
    pub async fn set_personal_memory_enabled(&self, user_id: &str, enabled: bool) -> Result<()> {
        self.db.write(
            "INSERT INTO agent_personal_memory_settings (user_id, enabled) VALUES (?1, ?2) ON CONFLICT(user_id) DO UPDATE SET enabled = excluded.enabled",
        )
        .bind(user_id)
        .bind(enabled)
        .execute()
        .await?;
        Ok(())
    }

    /// What goes into one person's run in one workspace: their entries that apply there, newest first, none when the memory is off.
    pub async fn personal_memory_for_run(&self, user_id: &str, workspace_id: &str) -> Result<Vec<String>> {
        let memory = self.personal_memory(user_id).await?;
        if !memory.enabled || !self.personal_memory_policy_for_workspace(workspace_id).await?.enabled {
            return Ok(Vec::new());
        }
        Ok(memory
            .entries
            .into_iter()
            .filter(|entry| entry.workspace_id.as_deref().is_none_or(|only| only == workspace_id))
            .map(|entry| entry.text)
            .collect())
    }
}

#[cfg(test)]
mod tests {
    use super::clean_entry;

    #[test]
    fn an_entry_is_one_line_and_bounded() {
        assert_eq!(
            clean_entry("  I prefer\nanswers in French ").unwrap(),
            "I prefer answers in French"
        );
        assert!(clean_entry("   ").is_err());
        assert!(clean_entry(&"a".repeat(280)).is_ok());
        assert!(clean_entry(&"a".repeat(281)).is_err());
    }

    crate::tests_postgres::on_both! {
        async fn entries_are_kept_rewritten_and_removed(storage) {
            let user = storage.create_user("me@example.com", "Me", "hash").await.unwrap().id;
            let entry = storage.add_personal_memory(&user, None, "I prefer French", None).await.unwrap();
            assert!(storage.add_personal_memory(&user, None, "i prefer french", None).await.is_err());
            storage.update_personal_memory(&user, &entry.id, "I prefer English").await.unwrap();
            assert!(storage.update_personal_memory("someone", &entry.id, "No").await.is_err());
            storage.set_personal_memory_enabled(&user, false).await.unwrap();
            let memory = storage.personal_memory(&user).await.unwrap();
            assert_eq!((memory.enabled, memory.entries[0].text.as_str()), (false, "I prefer English"));
            storage.delete_personal_memory(&user, &entry.id).await.unwrap();
            assert!(storage.delete_personal_memory(&user, &entry.id).await.is_err());
            storage.add_personal_memory(&user, None, "Short answers", None).await.unwrap();
            assert_eq!(storage.delete_all_personal_memory(&user).await.unwrap(), 1);
        }
    }

    crate::tests_postgres::on_both! {
        async fn a_run_reads_the_entries_that_apply(storage) {
            let (user, workspace, _) = crate::tests_postgres::person_workspace_file(storage, "guide.md").await;
            storage.add_personal_memory(&user, Some(&workspace), "Here only", None).await.unwrap();
            assert_eq!(storage.personal_memory_for_run(&user, &workspace).await.unwrap(), ["Here only"]);
            assert!(storage.personal_memory_for_run(&user, "elsewhere").await.unwrap().is_empty());
        }
    }
}
