//! Links a person or a file's front matter states between two things, with a relation that says how they relate
//! (V0.11.296). `supersedes` is not stored as a link: the file it replaces is marked superseded in its lifecycle, which is
//! what the rest of the product reads, and the relations view reads it from there.

use super::*;

/// The relations a typed link may have.
pub const TYPED_RELATIONS: [&str; 7] = [
    "supersedes",
    "amends",
    "depends_on",
    "implements",
    "decides",
    "contradicts",
    "see_also",
];

/// The kind in the `links` table for a kind a person names.
fn link_type(kind: &str) -> Option<&'static str> {
    match kind {
        "file" => Some("artifact"),
        "card" => Some("memory_card"),
        _ => None,
    }
}

impl StorageEngine {
    async fn thing_in_workspace(&self, workspace_id: &str, kind: &str, id: &str) -> Result<bool> {
        let sql = match kind {
            "file" => "SELECT COUNT(*) FROM artifacts WHERE id = ?1 AND workspace_id = ?2",
            "card" => "SELECT COUNT(*) FROM memory_cards WHERE id = ?1 AND workspace_id = ?2",
            _ => return Ok(false),
        };
        Ok(self.db.read(sql).bind(id).bind(workspace_id).scalar::<i64>().await? > 0)
    }

    /// States a link between two things of a workspace. Returns whether it is new.
    pub async fn add_typed_link(
        &self,
        workspace_id: &str,
        from: (&str, &str),
        to: (&str, &str),
        relation: &str,
        created_by: &str,
    ) -> Result<bool> {
        if !TYPED_RELATIONS.contains(&relation) || relation == "supersedes" {
            repomemo_domain::bail_invalid!("That is not a relation a link can have.");
        }
        let (Some(from_type), Some(to_type)) = (link_type(from.0), link_type(to.0)) else {
            repomemo_domain::bail_invalid!("A link joins files and memory cards.");
        };
        if from == to {
            repomemo_domain::bail_invalid!("A thing cannot be linked to itself.");
        }
        for (kind, id) in [from, to] {
            if !self.thing_in_workspace(workspace_id, kind, id).await? {
                repomemo_domain::bail_not_found!("Both ends of a link must be in this workspace.");
            }
        }
        let mut tx = self.db.begin().await?;
        let existing = tx
            .query(
                "SELECT COUNT(*) FROM links WHERE workspace_id = ?1 AND from_type = ?2 AND from_id = ?3 \
             AND to_type = ?4 AND to_id = ?5 AND relation_type = ?6",
            )
            .bind(workspace_id)
            .bind(from_type)
            .bind(from.1)
            .bind(to_type)
            .bind(to.1)
            .bind(relation)
            .scalar::<i64>()
            .await?;
        if existing > 0 {
            return Ok(false);
        }
        tx.query(
            "INSERT INTO links (id, workspace_id, from_id, from_type, to_id, to_type, relation_type, confidence, \
             created_by, metadata_json, created_at) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, NULL, ?8, '{}', ?9)",
        )
        .bind(Uuid::new_v4().to_string())
        .bind(workspace_id)
        .bind(from.1)
        .bind(from_type)
        .bind(to.1)
        .bind(to_type)
        .bind(relation)
        .bind(created_by)
        .bind(Utc::now().to_rfc3339())
        .execute()
        .await?;
        tx.commit().await?;
        Ok(true)
    }

    /// Takes a stated link away. Returns whether there was one.
    pub async fn remove_typed_link(
        &self,
        workspace_id: &str,
        from: (&str, &str),
        to: (&str, &str),
        relation: &str,
    ) -> Result<bool> {
        let (Some(from_type), Some(to_type)) = (link_type(from.0), link_type(to.0)) else {
            return Ok(false);
        };
        if !TYPED_RELATIONS.contains(&relation) {
            return Ok(false);
        }
        let removed = self
            .db
            .write(
                "DELETE FROM links WHERE workspace_id = ?1 AND from_type = ?2 AND from_id = ?3 AND to_type = ?4 \
             AND to_id = ?5 AND relation_type = ?6",
            )
            .bind(workspace_id)
            .bind(from_type)
            .bind(from.1)
            .bind(to_type)
            .bind(to.1)
            .bind(relation)
            .execute()
            .await?;
        Ok(removed > 0)
    }

    /// Replaces the typed links a file's front matter states with the ones it states now.
    pub async fn replace_front_matter_links(
        &self,
        workspace_id: &str,
        artifact_id: &str,
        links: &[(&str, &str)],
    ) -> Result<()> {
        self.db
            .write("DELETE FROM links WHERE from_type = 'artifact' AND from_id = ?1 AND created_by = 'front_matter'")
            .bind(artifact_id)
            .execute()
            .await?;
        for (relation, target_id) in links {
            self.add_typed_link(
                workspace_id,
                ("file", artifact_id),
                ("file", target_id),
                relation,
                "front_matter",
            )
            .await
            .ok();
        }
        Ok(())
    }

    /// The file a reference in front matter or a link names: a path, with or without the folder of the file that names it,
    /// or a title with or without `.md`. `None` when no file or more than one fits.
    pub async fn file_named(&self, workspace_id: &str, from_path: &str, reference: &str) -> Result<Option<String>> {
        let wanted = reference
            .trim()
            .trim_start_matches("./")
            .replace('\\', "/")
            .to_lowercase();
        if wanted.is_empty() {
            return Ok(None);
        }
        let folder = from_path
            .replace('\\', "/")
            .rsplit_once('/')
            .map(|(folder, _)| format!("{}/{wanted}", folder.to_lowercase()))
            .unwrap_or_else(|| wanted.clone());
        let found = self
            .db
            .read(
                "SELECT id FROM artifacts WHERE workspace_id = ?1 AND (lower(path) IN (?2, ?3) OR lower(title) = ?2 \
             OR replace(lower(title), '.md', '') = ?2) LIMIT 2",
            )
            .bind(workspace_id)
            .bind(&wanted)
            .bind(&folder)
            .scalar_all::<String>()
            .await?;
        Ok(match found.as_slice() {
            [only] => Some(only.clone()),
            _ => None,
        })
    }

    /// Marks `old` as replaced by `new`, the way the lifecycle's own form does (V0.11.296): its status becomes superseded and it
    /// names its replacement, so the stale-evidence logic follows. With a `person` the change is theirs, kept with their
    /// review; without one (a file's front matter says so) only the state changes. A file already replaced is left alone.
    pub async fn supersede_artifact(&self, old_id: &str, new_id: &str, person: Option<&str>) -> Result<bool> {
        if old_id == new_id {
            repomemo_domain::bail_invalid!("A file cannot replace itself.");
        }
        let current = self.get_artifact_lifecycle(old_id).await?;
        if current.status == "superseded" && current.superseded_by_artifact_id.as_deref() == Some(new_id) {
            return Ok(false);
        }
        match person {
            Some(person) => {
                self.save_artifact_lifecycle(
                    old_id,
                    person,
                    SaveArtifactLifecycle {
                        status: "superseded".to_owned(),
                        owner_user_id: current.owner.map(|owner| owner.id),
                        review_note: current.review_note,
                        superseded_by_artifact_id: Some(new_id.to_owned()),
                    },
                )
                .await?;
            }
            None => {
                self.db.write(
                    "UPDATE artifact_lifecycle SET status = 'superseded', superseded_by_artifact_id = ?2, updated_at = ?3 \
                     WHERE artifact_id = ?1",
                )
                .bind(old_id)
                .bind(new_id)
                .bind(Utc::now().to_rfc3339())
                .execute()
                .await?;
            }
        }
        Ok(true)
    }

    /// Takes the replacement away: the file is active again. Returns whether `old` was replaced by `new`.
    pub async fn restore_superseded(&self, old_id: &str, new_id: &str, person: &str) -> Result<bool> {
        let current = self.get_artifact_lifecycle(old_id).await?;
        if current.status != "superseded" || current.superseded_by_artifact_id.as_deref() != Some(new_id) {
            return Ok(false);
        }
        self.save_artifact_lifecycle(
            old_id,
            person,
            SaveArtifactLifecycle {
                status: "active".to_owned(),
                owner_user_id: current.owner.map(|owner| owner.id),
                review_note: current.review_note,
                superseded_by_artifact_id: None,
            },
        )
        .await?;
        Ok(true)
    }
}

#[cfg(test)]
mod tests {
    crate::tests_postgres::on_both! {
        async fn a_link_is_stated_once_and_taken_away(storage) {
            let (_, workspace, file) = crate::tests_postgres::person_workspace_file(storage, "guide.md").await;
            let other = crate::tests_postgres::add_file(storage, &workspace, "docs/other.md").await;
            let (from, to) = (("file", file.as_str()), ("file", other.as_str()));
            assert!(storage.add_typed_link(&workspace, from, to, "amends", "user").await.unwrap());
            assert!(!storage.add_typed_link(&workspace, from, to, "amends", "user").await.unwrap());
            assert!(storage.add_typed_link(&workspace, from, from, "amends", "user").await.is_err());
            assert!(storage.remove_typed_link(&workspace, from, to, "amends").await.unwrap());
            storage.replace_front_matter_links(&workspace, &file, &[("see_also", &other)]).await.unwrap();
            storage.replace_front_matter_links(&workspace, &file, &[]).await.unwrap();
            assert!(!storage.remove_typed_link(&workspace, from, to, "see_also").await.unwrap());
            let named = storage.file_named(&workspace, "docs/a.md", "./Other.md").await.unwrap();
            assert_eq!(named.as_deref(), Some(other.as_str()));
        }
    }

    crate::tests_postgres::on_both! {
        #[ignore = "needs collaboration.rs (V0.12.49)"]
        async fn a_file_is_replaced_and_restored(storage) {
            let (user, workspace, file) = crate::tests_postgres::person_workspace_file(storage, "old.md").await;
            let new = crate::tests_postgres::add_file(storage, &workspace, "new.md").await;
            assert!(storage.supersede_artifact(&file, &new, Some(&user)).await.unwrap());
            assert!(!storage.supersede_artifact(&file, &new, Some(&user)).await.unwrap());
            assert!(storage.restore_superseded(&file, &new, &user).await.unwrap());
        }
    }
}
