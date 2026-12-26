//! What changed in a workspace since a client last asked (V0.12.177). Triggers note each change (migration 0137); this reads them
//! in the order they happened.

use crate::*;
use repomemo_domain::{WorkspaceChange, WorkspaceChanges};

/// Between the parts of a cursor: the time, the kind and the id of the last change given.
const SEPARATOR: char = '|';

impl StorageEngine {
    /// The changes after `cursor`, or from the first one there is; each thing appears once, with its last change.
    // shortcut: what was removed is kept for as long as its workspace, prune it when a workspace has removed millions of files.
    pub async fn workspace_changes(
        &self,
        workspace_id: &str,
        cursor: Option<&str>,
        limit: i64,
    ) -> Result<WorkspaceChanges> {
        let after: Vec<&str> = cursor.map_or(vec!["", "", ""], |cursor| cursor.split(SEPARATOR).collect());
        let [time, kind, id] = after[..] else {
            repomemo_domain::bail_invalid!("That cursor was not given by this list.");
        };
        let settled: String = self.db.read(dialect::settled_until(self.db.backend())).scalar().await?;
        let mut rows = self
            .db
            .read(
                "SELECT changed_at, kind, item_id, removed FROM workspace_changes
                 WHERE workspace_id = ?1 AND changed_at < ?2 AND (changed_at, kind, item_id) > (?3, ?4, ?5)
                 ORDER BY changed_at, kind, item_id LIMIT ?6",
            )
            .bind(workspace_id)
            .bind(&settled)
            .bind(time)
            .bind(kind)
            .bind(id)
            .bind(limit + 1)
            .fetch_all_as::<(String, String, String, i64)>()
            .await?;
        let more = rows.len() as i64 > limit;
        rows.truncate(limit as usize);
        let changes: Vec<_> = rows
            .into_iter()
            .map(|(changed_at, kind, id, removed)| WorkspaceChange {
                kind,
                id,
                removed: removed != 0,
                changed_at,
            })
            .collect();
        let cursor = match changes.last() {
            Some(last) => Some([last.changed_at.as_str(), &last.kind, &last.id].join(&SEPARATOR.to_string())),
            None => cursor.map(str::to_owned),
        };
        Ok(WorkspaceChanges { changes, cursor, more })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    crate::tests_postgres::on_both! {
        async fn a_follower_is_told_of_each_change_once_and_of_what_went(storage) {
            let (person, workspace, file) = crate::tests_postgres::person_workspace_file(storage, "guide.md").await;
            // Changes of the very moment are given the next time.
            // On PostgreSQL they also wait for the other tests that write to the same database.
            let moment = || async {
                let asked = chrono::Utc::now().format("%Y-%m-%dT%H:%M:%S%.6fZ").to_string();
                loop {
                    tokio::time::sleep(std::time::Duration::from_millis(5)).await;
                    let settled: String = storage.db.read(dialect::settled_until(storage.db.backend())).scalar().await.unwrap();
                    if settled > asked {
                        break;
                    }
                }
            };
            let workspace_id = workspace.as_str();
            let since = |cursor: Option<String>| async move {
                moment().await;
                let found = storage.workspace_changes(workspace_id, cursor.as_deref(), 100).await.unwrap();
                assert!(!found.more);
                let seen: Vec<_> = found.changes.into_iter().map(|change| (change.kind, change.id, change.removed)).collect();
                (seen, found.cursor)
            };
            let told = |kind: &str, id: &str, removed: bool| (kind.to_owned(), id.to_owned(), removed);

            let (seen, cursor) = since(None).await;
            assert_eq!(seen, [told("file", &file, false)]);
            let (seen, cursor) = since(cursor).await;
            assert_eq!(seen, []);

            let card = storage.create_memory_card(&workspace, "Card", "Text", "user", None, &[]).await.unwrap().id;
            moment().await;
            let task = NewCollaborationTask {
                title: "Task".to_owned(),
                status: "open".to_owned(),
                priority: "low".to_owned(),
                ..NewCollaborationTask::default()
            };
            let task = storage.create_collaboration_task(&workspace, &person, task).await.unwrap().id;
            moment().await;
            let project = NewProject { name: "Project".to_owned(), status: "active".to_owned(), ..NewProject::default() };
            let project = storage.create_project(&workspace, &person, project).await.unwrap().id;
            let (seen, cursor) = since(cursor).await;
            assert_eq!(seen, [told("memory_card", &card, false), told("task", &task, false), told("project", &project, false)]);

            // Changed twice, told once; and gone.
            storage.update_artifact_title(&file, "One").await.unwrap();
            storage.update_artifact_title(&file, "Two").await.unwrap();
            moment().await;
            storage.delete_memory_card(&card).await.unwrap();
            let (seen, cursor) = since(cursor).await;
            assert_eq!(seen, [told("file", &file, false), told("memory_card", &card, true)]);

            let source = storage.get_artifact(&file).await.unwrap().summary.source_id;
            storage.quarantine_connector(&source, "access_denied", "403").await.unwrap();
            let (seen, cursor) = since(cursor).await;
            assert_eq!(seen, [told("file", &file, true)]);
            storage.release_connector_quarantine(&source).await.unwrap();
            let (seen, _) = since(cursor).await;
            assert_eq!(seen, [told("file", &file, false)]);

            // In pages: the same four things.
            let first = storage.workspace_changes(&workspace, None, 3).await.unwrap();
            assert!(first.more);
            let rest = storage.workspace_changes(&workspace, first.cursor.as_deref(), 3).await.unwrap();
            assert_eq!((first.changes.len(), rest.changes.len(), rest.more), (3, 1, false));
            assert!(storage.workspace_changes(&workspace, Some("yesterday"), 3).await.is_err());

            // A workspace goes with all that is in it.
            storage.db.write("DELETE FROM workspaces WHERE id = ?1").bind(&workspace).execute().await.unwrap();
        }
    }
}
