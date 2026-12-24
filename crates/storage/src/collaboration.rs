use super::*;

/// The columns and joins every task read shares; each query adds its own WHERE and ORDER BY. Read it with `task_select`.
const TASK_SELECT: &str = r#"
    SELECT
      task.id,
      task.workspace_id,
      COALESCE(task.number, 0) AS number,
      task.version,
      task.title,
      task.description,
      task.status,
      task.priority,
      assignee.id AS assignee_id,
      assignee.email AS assignee_email,
      assignee.display_name AS assignee_display_name,
      creator.id AS creator_id,
      creator.email AS creator_email,
      creator.display_name AS creator_display_name,
      task.artifact_id,
      task.project_id,
      project.name AS project_name,
      task.milestone_id,
      milestone.name AS milestone_name,
      task.parent_task_id,
      task.state_id,
      state.name AS state_name,
      parent.number AS parent_number,
      (SELECT COUNT(*) FROM workspace_tasks AS child WHERE child.parent_task_id = task.id) AS child_count,
      (SELECT COUNT(*) FROM workspace_tasks AS child WHERE child.parent_task_id = task.id AND child.status != 'done') AS open_child_count,
      (SELECT COUNT(*) FROM task_dependencies AS link JOIN workspace_tasks AS blocker ON blocker.id = link.blocker_task_id
        WHERE link.blocked_task_id = task.id AND blocker.status != 'done') AS open_blocker_count,
      (SELECT COUNT(*) FROM task_dependencies AS link WHERE link.blocker_task_id = task.id) AS blocks_count,
      (SELECT CAST(COALESCE(json_group_array(json_object('id', label.id, 'name', label.name, 'color', label.color)), '[]') AS TEXT)
         FROM task_label_links AS link JOIN task_labels AS label ON label.id = link.label_id
         WHERE link.task_id = task.id) AS labels_json,
      task.due_at,
      task.completed_at,
      task.created_at,
      task.updated_at
    FROM workspace_tasks AS task
    JOIN users AS creator ON creator.id = task.created_by_user_id
    LEFT JOIN users AS assignee ON assignee.id = task.assignee_user_id
    LEFT JOIN workspace_projects AS project ON project.id = task.project_id
    LEFT JOIN project_milestones AS milestone ON milestone.id = task.milestone_id
    LEFT JOIN workspace_tasks AS parent ON parent.id = task.parent_task_id
    LEFT JOIN workflow_states AS state ON state.id = task.state_id"#;

/// `TASK_SELECT` as `backend` spells it.
pub(crate) fn task_select(backend: dialect::Backend) -> String {
    dialect::json_build(backend, TASK_SELECT)
}

/// Gives the next number of a workspace's tasks. A number is only ever added, so a deleted task's number is never reused.
pub(crate) async fn take_task_number(tx: &mut db::Tx, workspace_id: &str) -> Result<i64> {
    let number = tx.query(
        "INSERT INTO workspace_task_counters (workspace_id, last_number) VALUES (?1, 1)
         ON CONFLICT(workspace_id) DO UPDATE SET last_number = workspace_task_counters.last_number + 1 RETURNING last_number",
    )
    .bind(workspace_id)
    .scalar()
    .await?;
    Ok(number)
}

impl StorageEngine {
    pub async fn list_collaboration_tasks(&self, workspace_id: &str) -> Result<Vec<CollaborationTask>> {
        let select = task_select(self.db.backend());
        let rows = self
            .db
            .read(format!(
                r#"{select}
            WHERE task.workspace_id = ?1
            ORDER BY
              CASE task.status WHEN 'in_progress' THEN 0 WHEN 'blocked' THEN 1 WHEN 'open' THEN 2 ELSE 3 END,
              CASE task.priority WHEN 'urgent' THEN 0 WHEN 'high' THEN 1 WHEN 'medium' THEN 2 ELSE 3 END,
              task.due_at IS NULL,
              task.due_at ASC,
              task.updated_at DESC, task.id"#
            ))
            .bind(workspace_id)
            .fetch_all_as::<CollaborationTaskRow>()
            .await?;
        Ok(rows.into_iter().map(CollaborationTask::from).collect())
    }

    /// These tasks of a workspace, in no order; one that is not there is left out.
    pub async fn collaboration_tasks_by_ids(
        &self,
        workspace_id: &str,
        ids: &[String],
    ) -> Result<Vec<CollaborationTask>> {
        if ids.is_empty() {
            return Ok(Vec::new());
        }
        let mut query = db::Statement::new(task_select(self.db.backend()));
        query.push(" WHERE task.workspace_id = ");
        query.push_bind(workspace_id);
        query.push(" AND task.id IN ");
        query.push_list(ids);
        let rows = self
            .db
            .read_statement(query)
            .fetch_all_as::<CollaborationTaskRow>()
            .await?;
        Ok(rows.into_iter().map(CollaborationTask::from).collect())
    }

    /// The open tasks assigned to a person in workspaces they still belong to (V0.11.422): the first `limit` in My work's order,
    /// with how many there are and how many are overdue, counted in SQL. `workspaces` narrows them for a token limited to some;
    /// `today` is the day in the person's time zone (V0.11.424), UTC's when `None`.
    pub async fn assigned_collaboration_tasks(
        &self,
        user_id: &str,
        workspaces: Option<&[String]>,
        today: Option<&str>,
        limit: i64,
    ) -> Result<AssignedTasks> {
        let now = Utc::now();
        let assigned = |select: &str| {
            let mut builder = db::Statement::new(format!(
                "{select} JOIN workspace_memberships AS membership ON membership.workspace_id = task.workspace_id AND membership.user_id = "
            ));
            builder
                .push_bind(user_id.to_owned())
                .push(" AND (membership.expires_at IS NULL OR membership.expires_at > ")
                .push_bind(now.to_rfc3339())
                .push(") WHERE task.assignee_user_id = ")
                .push_bind(user_id.to_owned())
                .push(" AND task.status != 'done'");
            match workspaces {
                Some([]) => {
                    builder.push(" AND 1 = 0");
                }
                Some(ids) => {
                    builder.push(" AND task.workspace_id IN ").push_list(ids);
                }
                None => {}
            }
            builder
        };
        let counts = assigned(&format!(
            "SELECT COUNT(*), CAST(COALESCE(SUM(CASE WHEN {} THEN 1 ELSE 0 END), 0) AS BIGINT) FROM workspace_tasks AS task",
            match today {
                Some(today) => crate::task_query::overdue_sql_on("task.due_at", today, now),
                None => crate::task_query::overdue_sql("task.due_at", now),
            }
        ));
        let (total, overdue): (i64, i64) = self.db.read_statement(counts).fetch_one_as().await?;
        let mut page = assigned(&task_select(self.db.backend()));
        page.push(
            " ORDER BY CASE task.priority WHEN 'urgent' THEN 0 WHEN 'high' THEN 1 WHEN 'medium' THEN 2 ELSE 3 END, \
             task.due_at IS NULL, task.due_at ASC, task.updated_at DESC, task.id LIMIT ",
        )
        .push_bind(limit.clamp(1, crate::MAX_TASK_PAGE));
        let rows = self
            .db
            .read_statement(page)
            .fetch_all_as::<CollaborationTaskRow>()
            .await?;
        Ok(AssignedTasks {
            tasks: rows.into_iter().map(CollaborationTask::from).collect(),
            total,
            overdue,
        })
    }

    /// A task by its number in the workspace (the 12 of `T-12`), or none.
    pub async fn get_collaboration_task_by_number(
        &self,
        workspace_id: &str,
        number: i64,
    ) -> Result<Option<CollaborationTask>> {
        let select = task_select(self.db.backend());
        let row = self
            .db
            .read(format!("{select} WHERE task.workspace_id = ?1 AND task.number = ?2"))
            .bind(workspace_id)
            .bind(number)
            .fetch_optional_as::<CollaborationTaskRow>()
            .await?;
        Ok(row.map(CollaborationTask::from))
    }

    pub async fn get_collaboration_task(&self, task_id: &str) -> Result<CollaborationTask> {
        let select = task_select(self.db.backend());
        let row = self
            .db
            .read(format!("{select} WHERE task.id = ?1"))
            .bind(task_id)
            .fetch_one_as::<CollaborationTaskRow>()
            .await?;
        Ok(CollaborationTask::from(row))
    }

    pub async fn create_collaboration_task(
        &self,
        workspace_id: &str,
        created_by_user_id: &str,
        task: NewCollaborationTask,
    ) -> Result<CollaborationTask> {
        let id = Uuid::new_v4().to_string();
        let now = Utc::now().to_rfc3339();
        let completed_at = (task.status == "done").then(|| now.clone());
        let mut transaction = self.db.begin().await?;
        let number = take_task_number(&mut transaction, workspace_id).await?;
        transaction
            .query(
                r#"
            INSERT INTO workspace_tasks (
              id, workspace_id, title, description, status, priority,
              assignee_user_id, created_by_user_id, artifact_id, due_at,
              completed_at, created_at, updated_at, project_id, number, milestone_id, parent_task_id, state_id
            ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14, ?15, ?16, ?17, ?18)
            "#,
            )
            .bind(&id)
            .bind(workspace_id)
            .bind(task.title)
            .bind(task.description)
            .bind(task.status)
            .bind(task.priority)
            .bind(task.assignee_user_id)
            .bind(created_by_user_id)
            .bind(task.artifact_id)
            .bind(task.due_at)
            .bind(completed_at)
            .bind(&now)
            .bind(&now)
            .bind(task.project_id.flatten())
            .bind(number)
            .bind(task.milestone_id.flatten())
            .bind(task.parent_task_id.flatten())
            .bind(task.state_id.flatten())
            .execute()
            .await?;
        transaction.commit().await?;
        self.sync_task_artifact_reference(&id).await?;
        self.get_collaboration_task(&id).await
    }

    /// Saves a task. When the save names the version it started from and the task has moved on since, nothing is written and
    /// the task as it is now is returned; the check is part of the write itself, so two saves from the same version cannot both
    /// succeed.
    pub async fn update_collaboration_task(&self, task_id: &str, task: NewCollaborationTask) -> Result<TaskUpdate> {
        let current = self.get_collaboration_task(task_id).await?;
        let now = Utc::now().to_rfc3339();
        let completed_at = if task.status == "done" {
            current.completed_at.or_else(|| Some(now.clone()))
        } else {
            None
        };
        // Left out of the request means unchanged; an empty value removes the task from its project.
        let project_id = match task.project_id {
            None => current.project_id.clone(),
            Some(project_id) => project_id,
        };
        let milestone_id = match task.milestone_id {
            None => current.milestone_id.clone(),
            Some(milestone_id) => milestone_id,
        };
        let parent_task_id = match task.parent_task_id {
            None => current.parent_task_id.clone(),
            Some(parent_task_id) => parent_task_id,
        };
        // The task keeps its named state only while the status still matches the state's category.
        let state_id = match task.state_id {
            Some(state_id) => state_id,
            None => match current.state_id.as_str() {
                id if repomemo_domain::BUILTIN_STATE_CATEGORIES.contains(&id) => None,
                id => {
                    let category: Option<String> = self
                        .db
                        .write("SELECT category FROM workflow_states WHERE id = ?1")
                        .bind(id)
                        .scalar_optional()
                        .await?;
                    category
                        .filter(|category| *category == task.status)
                        .map(|_| id.to_owned())
                }
            },
        };
        let expected_version = task.expected_version;
        let saved = self.db.write(
            r#"
            UPDATE workspace_tasks
            SET title = ?1, description = ?2, status = ?3, priority = ?4,
                assignee_user_id = ?5, artifact_id = ?6, due_at = ?7,
                completed_at = ?8, updated_at = ?9, project_id = ?11, milestone_id = ?13, parent_task_id = ?14, state_id = ?15, version = version + 1
            WHERE id = ?10 AND version = COALESCE(?12, version)
            "#,
        )
        .bind(task.title)
        .bind(task.description)
        .bind(task.status)
        .bind(task.priority)
        .bind(task.assignee_user_id)
        .bind(task.artifact_id)
        .bind(task.due_at)
        .bind(completed_at)
        .bind(now)
        .bind(task_id)
        .bind(project_id)
        .bind(expected_version)
        .bind(milestone_id)
        .bind(parent_task_id)
        .bind(state_id)
        .execute()
        .await?;
        if saved == 0 {
            return Ok(TaskUpdate::Stale(Box::new(self.get_collaboration_task(task_id).await?)));
        }
        self.sync_task_artifact_reference(task_id).await?;
        Ok(TaskUpdate::Saved(Box::new(self.get_collaboration_task(task_id).await?)))
    }

    pub async fn delete_collaboration_task(&self, task_id: &str) -> Result<()> {
        let mut transaction = self.db.begin().await?;
        // Remember the number, so a link to the task says it was deleted and the number is not reused.
        transaction.query(
            "INSERT INTO workspace_task_tombstones (workspace_id, number, deleted_at)
             SELECT workspace_id, number, ?2 FROM workspace_tasks WHERE id = ?1 AND number IS NOT NULL ON CONFLICT DO NOTHING",
        )
        .bind(task_id)
        .bind(Utc::now().to_rfc3339())
        .execute()
        .await?;
        let result = transaction
            .query("DELETE FROM workspace_tasks WHERE id = ?1")
            .bind(task_id)
            .execute()
            .await?;
        if result == 0 {
            repomemo_domain::bail_not_found!("Collaboration task was not found.");
        }
        transaction.commit().await?;
        Ok(())
    }

    /// The task with this number in this workspace, if it exists.
    pub async fn find_collaboration_task_by_number(
        &self,
        workspace_id: &str,
        number: i64,
    ) -> Result<Option<CollaborationTask>> {
        let select = task_select(self.db.backend());
        let row = self
            .db
            .read(format!("{select} WHERE task.workspace_id = ?1 AND task.number = ?2"))
            .bind(workspace_id)
            .bind(number)
            .fetch_optional_as::<CollaborationTaskRow>()
            .await?;
        Ok(row.map(CollaborationTask::from))
    }

    /// Whether a task with this number existed here and was deleted.
    pub async fn task_number_was_deleted(&self, workspace_id: &str, number: i64) -> Result<bool> {
        let found: i64 = self
            .db
            .read("SELECT COUNT(*) FROM workspace_task_tombstones WHERE workspace_id = ?1 AND number = ?2")
            .bind(workspace_id)
            .bind(number)
            .scalar()
            .await?;
        Ok(found > 0)
    }

    pub async fn list_saved_searches(&self, workspace_id: &str) -> Result<Vec<SavedSearch>> {
        let rows = self.db.read("SELECT search.id, search.workspace_id, search.name, search.query, search.artifact_types_json, search.languages_json, search.source_ids_json, search.result_limit, search.shared, creator.id AS creator_id, creator.email AS creator_email, creator.display_name AS creator_display_name, search.created_at, search.updated_at FROM workspace_saved_searches search JOIN users creator ON creator.id = search.created_by_user_id WHERE search.workspace_id = ?1 ORDER BY search.updated_at DESC, search.name ASC, search.id")
            .bind(workspace_id).fetch_all_as::<SavedSearchRow>().await?;
        Ok(rows.into_iter().map(SavedSearch::from).collect())
    }

    pub async fn list_visible_saved_searches(&self, workspace_id: &str, user_id: &str) -> Result<Vec<SavedSearch>> {
        let rows = self.db.read("SELECT search.id, search.workspace_id, search.name, search.query, search.artifact_types_json, search.languages_json, search.source_ids_json, search.result_limit, search.shared, creator.id AS creator_id, creator.email AS creator_email, creator.display_name AS creator_display_name, search.created_at, search.updated_at FROM workspace_saved_searches search JOIN users creator ON creator.id = search.created_by_user_id WHERE search.workspace_id = ?1 AND (search.shared = 1 OR search.created_by_user_id = ?2) ORDER BY search.updated_at DESC, search.name ASC, search.id")
            .bind(workspace_id).bind(user_id).fetch_all_as::<SavedSearchRow>().await?;
        Ok(rows.into_iter().map(SavedSearch::from).collect())
    }

    pub async fn create_saved_search(
        &self,
        workspace_id: &str,
        user_id: &str,
        search: NewSavedSearch,
    ) -> Result<SavedSearch> {
        let id = Uuid::new_v4().to_string();
        let now = Utc::now().to_rfc3339();
        self.db.write("INSERT INTO workspace_saved_searches (id, workspace_id, created_by_user_id, name, query, artifact_types_json, languages_json, source_ids_json, result_limit, shared, created_at, updated_at) VALUES (?1,?2,?3,?4,?5,?6,?7,?8,?9,0,?10,?10)")
            .bind(&id).bind(workspace_id).bind(user_id).bind(search.name).bind(search.query)
            .bind(serde_json::to_string(&search.artifact_types)?).bind(serde_json::to_string(&search.languages)?).bind(serde_json::to_string(&search.source_ids)?).bind(search.result_limit).bind(now).execute().await?;
        self.get_saved_search(&id).await
    }

    pub async fn get_saved_search(&self, search_id: &str) -> Result<SavedSearch> {
        let row = self.db.read("SELECT search.id, search.workspace_id, search.name, search.query, search.artifact_types_json, search.languages_json, search.source_ids_json, search.result_limit, search.shared, creator.id AS creator_id, creator.email AS creator_email, creator.display_name AS creator_display_name, search.created_at, search.updated_at FROM workspace_saved_searches search JOIN users creator ON creator.id = search.created_by_user_id WHERE search.id = ?1")
            .bind(search_id).fetch_one_as::<SavedSearchRow>().await?;
        Ok(SavedSearch::from(row))
    }

    pub async fn set_saved_search_sharing(&self, search_id: &str, shared: bool) -> Result<SavedSearch> {
        let changed = self
            .db
            .write("UPDATE workspace_saved_searches SET shared = ?2, updated_at = ?3 WHERE id = ?1")
            .bind(search_id)
            .bind(shared)
            .bind(Utc::now().to_rfc3339())
            .execute()
            .await?;
        if changed == 0 {
            repomemo_domain::bail_not_found!("Saved search was not found.");
        }
        self.get_saved_search(search_id).await
    }

    pub async fn delete_saved_search(&self, search_id: &str) -> Result<()> {
        let changed = self
            .db
            .write("DELETE FROM workspace_saved_searches WHERE id = ?1")
            .bind(search_id)
            .execute()
            .await?;
        if changed == 0 {
            repomemo_domain::bail_not_found!("Saved search was not found.");
        }
        Ok(())
    }

    pub async fn list_agent_conversations(&self, workspace_id: &str, user_id: &str) -> Result<Vec<AgentConversation>> {
        let rows = self.db.read(format!("{AGENT_CONVERSATION_SELECT} WHERE conversation.workspace_id = ?1 AND conversation.user_id = ?2 ORDER BY conversation.updated_at DESC, conversation.id"))
            .bind(workspace_id)
            .bind(user_id)
            .fetch_all_as::<AgentConversationRow>()
            .await?;
        Ok(rows.into_iter().map(AgentConversation::from).collect())
    }

    /// A person's chats across the workspaces given, newest first, a page at a time (V0.11.44). The workspaces are the ones they
    /// may read now: a chat of a workspace they lost is not listed.
    pub async fn list_agent_conversations_across(
        &self,
        user_id: &str,
        workspace_ids: &[String],
        limit: i64,
        offset: i64,
    ) -> Result<Vec<AgentConversation>> {
        let ids = serde_json::to_string(workspace_ids)?;
        let listed = dialect::json_items(self.db.backend(), "?2", "$");
        let rows = self.db.read(format!(
            "{AGENT_CONVERSATION_SELECT} WHERE conversation.user_id = ?1 AND conversation.workspace_id IN (SELECT value FROM {listed}) ORDER BY conversation.updated_at DESC, conversation.id LIMIT ?3 OFFSET ?4"
        ))
        .bind(user_id)
        .bind(ids)
        .bind(limit)
        .bind(offset)
        .fetch_all_as::<AgentConversationRow>()
        .await?;
        Ok(rows.into_iter().map(AgentConversation::from).collect())
    }

    /// The conversation when `user_id` owns it; anyone else gets "not found".
    pub async fn get_agent_conversation(&self, conversation_id: &str, user_id: &str) -> Result<AgentConversation> {
        self.db
            .read(format!(
                "{AGENT_CONVERSATION_SELECT} WHERE conversation.id = ?1 AND conversation.user_id = ?2"
            ))
            .bind(conversation_id)
            .bind(user_id)
            .fetch_optional_as::<AgentConversationRow>()
            .await?
            .map(AgentConversation::from)
            .ok_or_else(|| repomemo_domain::not_found!("Assistant conversation was not found."))
    }

    pub async fn create_agent_conversation(
        &self,
        workspace_id: &str,
        user_id: &str,
        title: &str,
    ) -> Result<AgentConversation> {
        let id = Uuid::new_v4().to_string();
        let now = Utc::now().to_rfc3339();
        self.db.write("INSERT INTO assistant_conversations (id, workspace_id, user_id, title, created_at, updated_at) VALUES (?1, ?2, ?3, ?4, ?5, ?5)")
            .bind(&id)
            .bind(workspace_id)
            .bind(user_id)
            .bind(title)
            .bind(now)
            .execute()
            .await?;
        self.get_agent_conversation(&id, user_id).await
    }

    pub async fn rename_agent_conversation(
        &self,
        conversation_id: &str,
        user_id: &str,
        title: &str,
    ) -> Result<AgentConversation> {
        let changed = self
            .db
            .write("UPDATE assistant_conversations SET title = ?3 WHERE id = ?1 AND user_id = ?2")
            .bind(conversation_id)
            .bind(user_id)
            .bind(title)
            .execute()
            .await?;
        if changed == 0 {
            repomemo_domain::bail_not_found!("Assistant conversation was not found.");
        }
        self.get_agent_conversation(conversation_id, user_id).await
    }

    pub async fn delete_agent_conversation(&self, conversation_id: &str, user_id: &str) -> Result<()> {
        let changed = self
            .db
            .write("DELETE FROM assistant_conversations WHERE id = ?1 AND user_id = ?2")
            .bind(conversation_id)
            .bind(user_id)
            .execute()
            .await?;
        if changed == 0 {
            repomemo_domain::bail_not_found!("Assistant conversation was not found.");
        }
        Ok(())
    }

    /// The rolling summary of a chat's older turns, when it has one (V0.9.48).
    pub async fn get_agent_summary(&self, conversation_id: &str) -> Result<Option<repomemo_domain::AgentSummary>> {
        let stored: Option<Option<String>> = self
            .db
            .read("SELECT summary_json FROM assistant_conversations WHERE id = ?1")
            .bind(conversation_id)
            .scalar_optional()
            .await?;
        Ok(stored
            .flatten()
            .and_then(|json| serde_json::from_str::<repomemo_domain::AgentSummary>(&json).ok()))
    }

    /// Stores the summary of a chat's older turns, or clears it.
    pub async fn set_agent_summary(
        &self,
        conversation_id: &str,
        summary: Option<&repomemo_domain::AgentSummary>,
    ) -> Result<()> {
        let json = summary.map(serde_json::to_string).transpose()?;
        self.db
            .write("UPDATE assistant_conversations SET summary_json = ?2 WHERE id = ?1")
            .bind(conversation_id)
            .bind(json)
            .execute()
            .await?;
        Ok(())
    }

    pub async fn list_agent_turns(&self, conversation_id: &str) -> Result<Vec<AgentTurn>> {
        let rows = self.db.read("SELECT id, conversation_id, position, label, request_json, reply_json, created_at FROM assistant_turns WHERE conversation_id = ?1 ORDER BY position")
            .bind(conversation_id)
            .fetch_all_as::<AgentTurnRow>()
            .await?;
        rows.into_iter().map(AgentTurn::try_from).collect()
    }

    /// The newest `limit` exchanges of a conversation, oldest first: one read never holds more (V0.11.475).
    pub(crate) async fn latest_agent_turns(&self, conversation_id: &str, limit: i64) -> Result<Vec<AgentTurn>> {
        let rows = self.db.read("SELECT id, conversation_id, position, label, request_json, reply_json, created_at FROM assistant_turns WHERE conversation_id = ?1 ORDER BY position DESC LIMIT ?2")
            .bind(conversation_id)
            .bind(limit)
            .fetch_all_as::<AgentTurnRow>()
            .await?;
        rows.into_iter().rev().map(AgentTurn::try_from).collect()
    }

    /// One stored exchange.
    pub async fn get_agent_turn(&self, turn_id: &str) -> Result<AgentTurn> {
        let row = self.db.read("SELECT id, conversation_id, position, label, request_json, reply_json, created_at FROM assistant_turns WHERE id = ?1")
            .bind(turn_id)
            .fetch_optional_as::<AgentTurnRow>()
            .await?
            .ok_or_else(|| anyhow::anyhow!("The assistant's message was not found."))?;
        AgentTurn::try_from(row)
    }

    /// Replaces the reply kept for an exchange, as when a proposal in it was confirmed or dismissed (V0.9.10).
    pub async fn update_agent_turn_reply(&self, turn_id: &str, reply: &AgentReply) -> Result<()> {
        self.db
            .write("UPDATE assistant_turns SET reply_json = ?2 WHERE id = ?1")
            .bind(turn_id)
            .bind(serde_json::to_string(reply)?)
            .execute()
            .await?;
        Ok(())
    }

    /// Stores a finished exchange at the end of the conversation and marks the
    /// conversation as recently used.
    pub async fn append_agent_turn(
        &self,
        conversation_id: &str,
        label: &str,
        request: &AgentMessage,
        reply: &AgentReply,
    ) -> Result<AgentTurn> {
        let id = Uuid::new_v4().to_string();
        let now = Utc::now().to_rfc3339();
        let mut transaction = self.db.begin().await?;
        transaction.lock("assistant_conversations", conversation_id).await?;
        transaction.query("INSERT INTO assistant_turns (id, conversation_id, position, label, request_json, reply_json, created_at) VALUES (?1, ?2, (SELECT COALESCE(MAX(position), 0) + 1 FROM assistant_turns WHERE conversation_id = ?2), ?3, ?4, ?5, ?6)")
            .bind(&id)
            .bind(conversation_id)
            .bind(label)
            .bind(serde_json::to_string(request)?)
            .bind(serde_json::to_string(reply)?)
            .bind(&now)
            .execute()
            .await?;
        transaction
            .query("UPDATE assistant_conversations SET updated_at = ?2 WHERE id = ?1")
            .bind(conversation_id)
            .bind(&now)
            .execute()
            .await?;
        transaction.commit().await?;
        let row = self.db.read("SELECT id, conversation_id, position, label, request_json, reply_json, created_at FROM assistant_turns WHERE id = ?1")
            .bind(&id)
            .fetch_one_as::<AgentTurnRow>()
            .await?;
        AgentTurn::try_from(row)
    }

    pub async fn list_task_checklist_items(&self, task_id: &str) -> Result<Vec<TaskChecklistItem>> {
        let rows = self.db.read("SELECT item.id,item.task_id,item.workspace_id,item.body,item.position,item.completed_at,completed.id AS completed_by_id,completed.email AS completed_by_email,completed.display_name AS completed_by_display_name,creator.id AS creator_id,creator.email AS creator_email,creator.display_name AS creator_display_name,item.created_at,item.updated_at FROM workspace_task_checklist_items item JOIN users creator ON creator.id=item.created_by_user_id LEFT JOIN users completed ON completed.id=item.completed_by_user_id WHERE item.task_id=?1 ORDER BY item.position,item.created_at,item.id")
            .bind(task_id).fetch_all_as::<TaskChecklistItemRow>().await?;
        Ok(rows.into_iter().map(TaskChecklistItem::from).collect())
    }

    pub async fn create_task_checklist_item(
        &self,
        task_id: &str,
        workspace_id: &str,
        user_id: &str,
        item: NewTaskChecklistItem,
    ) -> Result<TaskChecklistItem> {
        let id = Uuid::new_v4().to_string();
        let now = Utc::now().to_rfc3339();
        let mut tx = self.db.begin().await?;
        tx.lock("workspace_tasks", task_id).await?;
        tx.query(
            "INSERT INTO workspace_task_checklist_items (id, task_id, workspace_id, created_by_user_id, body, position, created_at, updated_at) \
             VALUES (?1, ?2, ?3, ?4, ?5, (SELECT COALESCE(MAX(position), -1) + 1 FROM workspace_task_checklist_items WHERE task_id = ?2), ?6, ?6)",
        )
        .bind(&id)
        .bind(task_id)
        .bind(workspace_id)
        .bind(user_id)
        .bind(item.body)
        .bind(now)
        .execute()
        .await?;
        tx.commit().await?;
        self.get_task_checklist_item(&id).await
    }

    pub async fn get_task_checklist_item(&self, item_id: &str) -> Result<TaskChecklistItem> {
        let row=self.db.read("SELECT item.id,item.task_id,item.workspace_id,item.body,item.position,item.completed_at,completed.id AS completed_by_id,completed.email AS completed_by_email,completed.display_name AS completed_by_display_name,creator.id AS creator_id,creator.email AS creator_email,creator.display_name AS creator_display_name,item.created_at,item.updated_at FROM workspace_task_checklist_items item JOIN users creator ON creator.id=item.created_by_user_id LEFT JOIN users completed ON completed.id=item.completed_by_user_id WHERE item.id=?1").bind(item_id).fetch_one_as::<TaskChecklistItemRow>().await?;
        Ok(TaskChecklistItem::from(row))
    }

    pub async fn toggle_task_checklist_item(
        &self,
        item_id: &str,
        user_id: &str,
        completed: bool,
    ) -> Result<TaskChecklistItem> {
        let now = Utc::now().to_rfc3339();
        self.db.write("UPDATE workspace_task_checklist_items SET completed_at=?1, completed_by_user_id=?2, updated_at=?3 WHERE id=?4").bind(if completed { Some(now.clone()) } else { None }).bind(if completed { Some(user_id) } else { None }).bind(now).bind(item_id).execute().await?;
        self.get_task_checklist_item(item_id).await
    }

    pub async fn delete_task_checklist_item(&self, item_id: &str) -> Result<()> {
        let changed = self
            .db
            .write("DELETE FROM workspace_task_checklist_items WHERE id=?1")
            .bind(item_id)
            .execute()
            .await?;
        if changed == 0 {
            repomemo_domain::bail_not_found!("Checklist item was not found.");
        }
        Ok(())
    }

    pub async fn list_artifact_comments(&self, artifact_id: &str) -> Result<Vec<ArtifactComment>> {
        let rows = self
            .db
            .read(
                r#"
            SELECT
              comment.id,
              comment.workspace_id,
              comment.artifact_id,
              author.id AS author_id,
              author.email AS author_email,
              author.display_name AS author_display_name,
              comment.body,
              comment.created_at,
              comment.updated_at
            FROM artifact_comments AS comment
            JOIN users AS author ON author.id = comment.author_user_id
            WHERE comment.artifact_id = ?1
            ORDER BY comment.created_at ASC, comment.id ASC
            "#,
            )
            .bind(artifact_id)
            .fetch_all_as::<ArtifactCommentRow>()
            .await?;
        Ok(rows.into_iter().map(ArtifactComment::from).collect())
    }

    pub async fn get_artifact_comment(&self, comment_id: &str) -> Result<ArtifactComment> {
        let row = self
            .db
            .read(
                r#"
            SELECT
              comment.id,
              comment.workspace_id,
              comment.artifact_id,
              author.id AS author_id,
              author.email AS author_email,
              author.display_name AS author_display_name,
              comment.body,
              comment.created_at,
              comment.updated_at
            FROM artifact_comments AS comment
            JOIN users AS author ON author.id = comment.author_user_id
            WHERE comment.id = ?1
            "#,
            )
            .bind(comment_id)
            .fetch_one_as::<ArtifactCommentRow>()
            .await?;
        Ok(ArtifactComment::from(row))
    }

    pub async fn create_artifact_comment(
        &self,
        workspace_id: &str,
        artifact_id: &str,
        author_user_id: &str,
        body: &str,
    ) -> Result<ArtifactComment> {
        let id = Uuid::new_v4().to_string();
        let now = Utc::now().to_rfc3339();
        self.db
            .write(
                r#"
            INSERT INTO artifact_comments (
              id, workspace_id, artifact_id, author_user_id, body, created_at, updated_at
            ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)
            "#,
            )
            .bind(&id)
            .bind(workspace_id)
            .bind(artifact_id)
            .bind(author_user_id)
            .bind(body)
            .bind(&now)
            .bind(&now)
            .execute()
            .await?;
        self.get_artifact_comment(&id).await
    }

    pub async fn update_artifact_comment(&self, comment_id: &str, body: &str) -> Result<ArtifactComment> {
        self.db
            .write("UPDATE artifact_comments SET body = ?1, updated_at = ?2 WHERE id = ?3")
            .bind(body)
            .bind(Utc::now().to_rfc3339())
            .bind(comment_id)
            .execute()
            .await?;
        self.get_artifact_comment(comment_id).await
    }

    pub async fn delete_artifact_comment(&self, comment_id: &str) -> Result<()> {
        let result = self
            .db
            .write("DELETE FROM artifact_comments WHERE id = ?1")
            .bind(comment_id)
            .execute()
            .await?;
        if result == 0 {
            repomemo_domain::bail_not_found!("Artifact comment was not found.");
        }
        Ok(())
    }

    pub async fn get_artifact_lifecycle(&self, artifact_id: &str) -> Result<ArtifactLifecycle> {
        let artifact = self.get_artifact_summary(artifact_id).await?;
        let now = Utc::now().to_rfc3339();
        self.db
            .write(
                r#"
            INSERT INTO artifact_lifecycle (
              artifact_id, workspace_id, status, owner_user_id, review_note,
              reviewed_by_user_id, reviewed_at, superseded_by_artifact_id, created_at, updated_at
            ) VALUES (?1, ?2, 'active', NULL, '', NULL, NULL, NULL, ?3, ?3) ON CONFLICT DO NOTHING"#,
            )
            .bind(artifact_id)
            .bind(&artifact.workspace_id)
            .bind(now)
            .execute()
            .await?;

        let row = self
            .db
            .read(
                r#"
            SELECT
              lifecycle.artifact_id,
              lifecycle.workspace_id,
              lifecycle.status,
              owner.id AS owner_id,
              owner.email AS owner_email,
              owner.display_name AS owner_display_name,
              lifecycle.review_note,
              reviewer.id AS reviewer_id,
              reviewer.email AS reviewer_email,
              reviewer.display_name AS reviewer_display_name,
              lifecycle.reviewed_at,
              lifecycle.superseded_by_artifact_id,
              lifecycle.created_at,
              lifecycle.updated_at
            FROM artifact_lifecycle AS lifecycle
            LEFT JOIN users AS owner ON owner.id = lifecycle.owner_user_id
            LEFT JOIN users AS reviewer ON reviewer.id = lifecycle.reviewed_by_user_id
            WHERE lifecycle.artifact_id = ?1
            "#,
            )
            .bind(artifact_id)
            .fetch_one_as::<ArtifactLifecycleRow>()
            .await?;
        Ok(ArtifactLifecycle::from(row))
    }

    pub async fn save_artifact_lifecycle(
        &self,
        artifact_id: &str,
        actor_user_id: &str,
        lifecycle: SaveArtifactLifecycle,
    ) -> Result<ArtifactLifecycle> {
        let artifact = self.get_artifact_summary(artifact_id).await?;
        let now = Utc::now().to_rfc3339();
        self.db
            .write(
                r#"
            INSERT INTO artifact_lifecycle (
              artifact_id, workspace_id, status, owner_user_id, review_note,
              reviewed_by_user_id, reviewed_at, superseded_by_artifact_id, created_at, updated_at
            ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?7, ?7)
            ON CONFLICT(artifact_id) DO UPDATE SET
              status = excluded.status,
              owner_user_id = excluded.owner_user_id,
              review_note = excluded.review_note,
              reviewed_by_user_id = excluded.reviewed_by_user_id,
              reviewed_at = excluded.reviewed_at,
              superseded_by_artifact_id = excluded.superseded_by_artifact_id,
              updated_at = excluded.updated_at
            "#,
            )
            .bind(artifact_id)
            .bind(&artifact.workspace_id)
            .bind(&lifecycle.status)
            .bind(&lifecycle.owner_user_id)
            .bind(&lifecycle.review_note)
            .bind(actor_user_id)
            .bind(&now)
            .bind(&lifecycle.superseded_by_artifact_id)
            .execute()
            .await?;

        let action = if lifecycle.status == "superseded" {
            "artifact_superseded"
        } else {
            "lifecycle_updated"
        };
        let detail = format!("Evidence lifecycle changed to {}.", lifecycle.status);
        self.db.write("INSERT INTO artifact_lifecycle_events (id, artifact_id, actor_user_id, action, detail, created_at) VALUES (?1, ?2, ?3, ?4, ?5, ?6)")
            .bind(Uuid::new_v4().to_string())
            .bind(artifact_id)
            .bind(actor_user_id)
            .bind(action)
            .bind(detail)
            .bind(now)
            .execute()
            .await?;
        self.get_artifact_lifecycle(artifact_id).await
    }

    pub async fn list_artifact_lifecycle_events(&self, artifact_id: &str) -> Result<Vec<ArtifactLifecycleEvent>> {
        let rows = self
            .db
            .read(
                r#"
            SELECT event.id, event.artifact_id,
              actor.id AS actor_id, actor.email AS actor_email, actor.display_name AS actor_display_name,
              event.action, event.detail, event.created_at
            FROM artifact_lifecycle_events AS event
            LEFT JOIN users AS actor ON actor.id = event.actor_user_id
            WHERE event.artifact_id = ?1
            ORDER BY event.created_at DESC, event.id DESC
            "#,
            )
            .bind(artifact_id)
            .fetch_all_as::<ArtifactLifecycleEventRow>()
            .await?;
        Ok(rows.into_iter().map(ArtifactLifecycleEvent::from).collect())
    }

    pub async fn create_shared_notification(&self, notification: NewSharedNotification) -> Result<SharedNotification> {
        let id = Uuid::new_v4().to_string();
        let now = Utc::now().to_rfc3339();
        self.db
            .write(
                r#"
            INSERT INTO workspace_notifications (
              id, user_id, workspace_id, notification_type, title, body, href, read_at, created_at
            ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, NULL, ?8)
            "#,
            )
            .bind(&id)
            .bind(&notification.user_id)
            .bind(&notification.workspace_id)
            .bind(&notification.notification_type)
            .bind(notification.title)
            .bind(notification.body)
            .bind(notification.href)
            .bind(now)
            .execute()
            .await?;
        self.emit_account(
            &notification.user_id,
            AccountChange::Notification {
                kind: notification.notification_type,
                workspace_id: notification.workspace_id,
            },
        );
        self.get_shared_notification(&id).await
    }

    pub async fn list_shared_notifications(&self, user_id: &str) -> Result<Vec<SharedNotification>> {
        let rows = self
            .db
            .read(
                r#"
            SELECT id, workspace_id, notification_type, title, body, href, read_at, created_at
            FROM workspace_notifications
            WHERE user_id = ?1
            ORDER BY CASE WHEN read_at IS NULL THEN 0 ELSE 1 END, created_at DESC, id DESC
            LIMIT 100
            "#,
            )
            .bind(user_id)
            .fetch_all_as::<SharedNotificationRow>()
            .await?;
        Ok(rows.into_iter().map(SharedNotification::from).collect())
    }

    pub async fn mark_shared_notification_read(
        &self,
        notification_id: &str,
        user_id: &str,
    ) -> Result<SharedNotification> {
        let now = Utc::now().to_rfc3339();
        let result = self
            .db
            .write("UPDATE workspace_notifications SET read_at = COALESCE(read_at, ?1) WHERE id = ?2 AND user_id = ?3")
            .bind(now)
            .bind(notification_id)
            .bind(user_id)
            .execute()
            .await?;
        if result == 0 {
            repomemo_domain::bail_not_found!("Notification was not found.");
        }
        self.get_shared_notification(notification_id).await
    }

    pub async fn mark_all_shared_notifications_read(&self, user_id: &str) -> Result<()> {
        self.db
            .write("UPDATE workspace_notifications SET read_at = ?1 WHERE user_id = ?2 AND read_at IS NULL")
            .bind(Utc::now().to_rfc3339())
            .bind(user_id)
            .execute()
            .await?;
        Ok(())
    }

    pub(crate) async fn get_shared_notification(&self, notification_id: &str) -> Result<SharedNotification> {
        let row = self.db.read(
            "SELECT id, workspace_id, notification_type, title, body, href, read_at, created_at FROM workspace_notifications WHERE id = ?1",
        )
        .bind(notification_id)
        .fetch_one_as::<SharedNotificationRow>()
        .await?;
        Ok(SharedNotification::from(row))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    crate::tests_postgres::on_both! {
        async fn items_added_at_once_get_a_position_each(storage) {
            let (user, workspace, _) = crate::tests_postgres::person_workspace_file(storage, "guide.md").await;
            let new = NewCollaborationTask { title: "First".into(), status: "open".into(), priority: "low".into(), ..Default::default() };
            let task = storage.create_collaboration_task(&workspace, &user, new).await.unwrap().id;
            let mut adding = tokio::task::JoinSet::new();
            for body in ["one", "two", "three", "four", "five", "six"] {
                let (storage, task, workspace, user) = (storage.clone(), task.clone(), workspace.clone(), user.clone());
                adding.spawn(async move {
                    let item = NewTaskChecklistItem { body: body.to_owned() };
                    storage.create_task_checklist_item(&task, &workspace, &user, item).await.unwrap()
                });
            }
            assert_eq!(adding.join_all().await.len(), 6);
            let positions: Vec<i64> = storage.list_task_checklist_items(&task).await.unwrap().iter().map(|item| item.position).collect();
            assert_eq!(positions, [0, 1, 2, 3, 4, 5]);
        }
    }
}
