use super::*;

impl StorageEngine {
    pub async fn record_workspace_activity(
        &self,
        workspace_id: &str,
        actor_user_id: Option<&str>,
        action: &str,
        subject_type: &str,
        subject_id: Option<&str>,
        summary: &str,
    ) -> Result<()> {
        let event_id = Uuid::new_v4().to_string();
        let created_at = Utc::now().to_rfc3339();
        self.db.write(
            "INSERT INTO workspace_activity (id, workspace_id, actor_user_id, action, subject_type, subject_id, summary, created_at) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
        )
        .bind(&event_id)
        .bind(workspace_id)
        .bind(actor_user_id)
        .bind(action)
        .bind(subject_type)
        .bind(subject_id)
        .bind(summary)
        .bind(&created_at)
        .execute()
        .await?;

        // Told to the workspace's webhooks too (V0.12.183); one that cannot be queued never undoes what was done.
        if let Some(event) = crate::outbound_events::event_of_activity(action, subject_type) {
            let data = crate::outbound_events::data_of_activity(event, action, subject_type, subject_id, actor_user_id);
            if let Err(error) = self.enqueue_outbound_event(workspace_id, event, &data).await {
                tracing::warn!(event, error = %error, "An outbound event could not be queued");
            }
        }

        // Emit only if someone is listening. Fetching the joined actor row
        // is cheap and keeps SSE payloads identical to the REST list view.
        if self
            .activity_observer
            .read()
            .ok()
            .and_then(|guard| guard.as_ref().map(|_| ()))
            .is_some()
        {
            if let Ok(Some(event)) = self.get_workspace_activity_event(&event_id).await {
                self.emit_activity(&event);
            }
        }
        Ok(())
    }

    pub(crate) async fn get_workspace_activity_event(&self, event_id: &str) -> Result<Option<WorkspaceActivityEvent>> {
        let row = self
            .db
            .read(
                r#"
            SELECT
              activity.id,
              activity.workspace_id,
              actor.id AS actor_id,
              actor.email AS actor_email,
              actor.display_name AS actor_display_name,
              activity.action,
              activity.subject_type,
              activity.subject_id,
              activity.summary,
              activity.created_at
            FROM workspace_activity AS activity
            LEFT JOIN users AS actor ON actor.id = activity.actor_user_id
            WHERE activity.id = ?1
            "#,
            )
            .bind(event_id)
            .fetch_optional_as::<WorkspaceActivityRow>()
            .await?;
        Ok(row.map(WorkspaceActivityEvent::from))
    }

    pub async fn list_workspace_activity(&self, workspace_id: &str, limit: i64) -> Result<Vec<WorkspaceActivityEvent>> {
        let rows = self
            .db
            .read(
                r#"
            SELECT
              activity.id,
              activity.workspace_id,
              actor.id AS actor_id,
              actor.email AS actor_email,
              actor.display_name AS actor_display_name,
              activity.action,
              activity.subject_type,
              activity.subject_id,
              activity.summary,
              activity.created_at
            FROM workspace_activity AS activity
            LEFT JOIN users AS actor ON actor.id = activity.actor_user_id
            WHERE activity.workspace_id = ?1
            ORDER BY activity.created_at DESC, activity.id DESC
            LIMIT ?2
            "#,
            )
            .bind(workspace_id)
            .bind(limit.clamp(1, 100))
            .fetch_all_as::<WorkspaceActivityRow>()
            .await?;

        Ok(rows.into_iter().map(WorkspaceActivityEvent::from).collect())
    }

    pub async fn list_user_activity(&self, user_id: &str, limit: i64) -> Result<Vec<WorkspaceActivityEvent>> {
        let rows = self
            .db
            .read(
                r#"
            SELECT
              activity.id,
              activity.workspace_id,
              actor.id AS actor_id,
              actor.email AS actor_email,
              actor.display_name AS actor_display_name,
              activity.action,
              activity.subject_type,
              activity.subject_id,
              activity.summary,
              activity.created_at
            FROM workspace_activity AS activity
            LEFT JOIN users AS actor ON actor.id = activity.actor_user_id
            WHERE activity.actor_user_id = ?1
            ORDER BY activity.created_at DESC, activity.id DESC
            LIMIT ?2
            "#,
            )
            .bind(user_id)
            .bind(limit.clamp(1, 100))
            .fetch_all_as::<WorkspaceActivityRow>()
            .await?;
        Ok(rows.into_iter().map(WorkspaceActivityEvent::from).collect())
    }

    pub async fn workspace_activity_by_day(&self, workspace_id: &str, since: &str) -> Result<Vec<(String, i64)>> {
        Ok(self
            .db
            .read(
                r#"
            SELECT substr(created_at, 1, 10) AS day, COUNT(*) AS count
            FROM workspace_activity
            WHERE workspace_id = ?1 AND created_at >= ?2
            GROUP BY day
            ORDER BY day ASC
            "#,
            )
            .bind(workspace_id)
            .bind(since)
            .fetch_all_as::<(String, i64)>()
            .await?)
    }

    pub async fn user_activity_by_day(&self, user_id: &str, since: &str) -> Result<Vec<(String, i64)>> {
        Ok(self
            .db
            .read(
                r#"
            SELECT substr(created_at, 1, 10) AS day, COUNT(*) AS count
            FROM workspace_activity
            WHERE actor_user_id = ?1 AND created_at >= ?2
            GROUP BY day
            ORDER BY day ASC
            "#,
            )
            .bind(user_id)
            .bind(since)
            .fetch_all_as::<(String, i64)>()
            .await?)
    }

    pub async fn workspace_collaboration_counts(&self, workspace_id: &str) -> Result<WorkspaceCollaborationCounts> {
        let rows = self
            .db
            .read("SELECT status, COUNT(*) FROM workspace_tasks WHERE workspace_id = ?1 GROUP BY status")
            .bind(workspace_id)
            .fetch_all_as::<(String, i64)>()
            .await?;
        let mut counts = WorkspaceCollaborationCounts::default();
        for (status, count) in rows {
            match status.as_str() {
                "open" => counts.open_tasks = count,
                "in_progress" => counts.in_progress_tasks = count,
                "blocked" => counts.blocked_tasks = count,
                "done" => counts.completed_tasks = count,
                _ => {}
            }
        }
        counts.overdue_tasks = self
            .db
            .read(format!(
                "SELECT COUNT(*) FROM workspace_tasks WHERE workspace_id = ?1 AND status != 'done' AND {}",
                crate::task_query::overdue_sql("due_at", Utc::now())
            ))
            .bind(workspace_id)
            .scalar::<i64>()
            .await?;
        counts.comments = self
            .db
            .read("SELECT COUNT(*) FROM artifact_comments WHERE workspace_id = ?1")
            .bind(workspace_id)
            .scalar::<i64>()
            .await?;
        Ok(counts)
    }

    pub async fn workspace_overview(&self, workspace_id: &str) -> Result<WorkspaceOverview> {
        Ok(WorkspaceOverview {
            workspace_id: workspace_id.to_owned(),
            source_count: self.count_for_workspace("sources", workspace_id).await?,
            artifact_count: self.count_for_workspace("artifacts", workspace_id).await?,
            chunk_count: self.count_for_workspace("chunks", workspace_id).await?,
            symbol_count: self.count_for_workspace("symbols", workspace_id).await?,
            memory_card_count: self.count_for_workspace("memory_cards", workspace_id).await?,
        })
    }
}

#[cfg(test)]
mod tests {
    crate::tests_postgres::on_both! {
        async fn what_happened_is_listed_and_counted_by_day(storage) {
            let (user, workspace, file) = crate::tests_postgres::person_workspace_file(storage, "guide.md").await;
            storage.db.write("DELETE FROM workspace_activity").execute().await.unwrap();
            for (actor, summary) in [(Some(user.as_str()), "Read the guide."), (None, "Indexed the guide.")] {
                storage
                    .record_workspace_activity(&workspace, actor, "test", "artifact", Some(&file), summary)
                    .await
                    .unwrap();
            }
            let events = storage.list_workspace_activity(&workspace, 10).await.unwrap();
            assert_eq!(events.iter().map(|event| event.summary.as_str()).collect::<Vec<_>>(), ["Indexed the guide.", "Read the guide."]);
            assert_eq!(events[1].actor.as_ref().unwrap().display_name, "Me");
            assert!(events[0].actor.is_none());
            assert_eq!(storage.list_user_activity(&user, 10).await.unwrap().len(), 1);
            assert_eq!(storage.get_workspace_activity_event(&events[0].id).await.unwrap().unwrap().id, events[0].id);
            let day = events[0].created_at[..10].to_owned();
            assert_eq!(storage.workspace_activity_by_day(&workspace, "2020").await.unwrap(), [(day.clone(), 2)]);
            assert_eq!(storage.user_activity_by_day(&user, "2020").await.unwrap(), [(day, 1)]);

            storage
                .db
                .write("INSERT INTO workspace_tasks (id, workspace_id, number, title, description, status, priority, created_by_user_id, due_at, created_at, updated_at) VALUES ('t', ?1, 1, 'T', '', 'open', 'medium', ?2, '2020-01-01', '', '')")
                .bind(&workspace)
                .bind(&user)
                .execute()
                .await
                .unwrap();
            let counts = storage.workspace_collaboration_counts(&workspace).await.unwrap();
            assert_eq!((counts.open_tasks, counts.overdue_tasks, counts.comments), (1, 1, 0));
            let overview = storage.workspace_overview(&workspace).await.unwrap();
            assert_eq!((overview.source_count, overview.artifact_count, overview.memory_card_count), (1, 1, 0));
        }
    }
}
