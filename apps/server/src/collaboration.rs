use crate::*;
use repomemo_domain::{TaskAttempt, TaskConflict, TaskConflictError, TaskDetail};
use repomemo_storage::TaskUpdate;

#[derive(Debug, Deserialize)]
pub(crate) struct TaskListFilter {
    /// Only the tasks that carry this label (V0.7.10). A label filters; it never limits who can see a task.
    label: Option<String>,
}

pub(crate) async fn list_collaboration_tasks(
    subject: AuthenticatedSubject,
    State(state): State<AppState>,
    Path(workspace_id): Path<String>,
    Query(filter): Query<TaskListFilter>,
    Query(page): Query<ListPage>,
) -> Result<(HeaderMap, Json<Vec<CollaborationTask>>), ApiError> {
    require_workspace_read(&state, &subject, &workspace_id).await?;
    let tasks = match filter.label.as_deref() {
        Some(label_id) => {
            state
                .storage
                .list_collaboration_tasks_by_label(&workspace_id, label_id)
                .await
        }
        None => state.storage.list_collaboration_tasks(&workspace_id).await,
    };
    page.of(tasks.map_err(map_storage_error)?, |task| &task.id)
}

pub(crate) async fn get_collaboration_task(
    subject: AuthenticatedSubject,
    State(state): State<AppState>,
    Path(task_id): Path<String>,
) -> Result<Json<CollaborationTask>, ApiError> {
    let task = state
        .storage
        .get_collaboration_task(&task_id)
        .await
        .map_err(map_storage_error)?;
    require_workspace_read(&state, &subject, &task.workspace_id).await?;
    Ok(Json(task))
}

pub(crate) async fn create_collaboration_task(
    subject: AuthenticatedSubject,
    State(state): State<AppState>,
    Path(workspace_id): Path<String>,
    Json(request): Json<SaveCollaborationTaskRequest>,
) -> Result<(StatusCode, Json<CollaborationTask>), ApiError> {
    require_workspace_write(&state, &subject, &workspace_id).await?;
    // Every citation is checked before the task is made, so a bad one leaves nothing behind.
    let mut citations = Vec::new();
    for reference in &request.references {
        let note = crate::task_references::check_task_reference_input(&reference.kind, &reference.note)?;
        state
            .storage
            .check_reference_target(&workspace_id, &reference.kind, reference.target_id.trim())
            .await
            .map_err(map_storage_error)?;
        citations.push((reference.kind.clone(), reference.target_id.trim().to_owned(), note));
    }
    let payload = normalize_collaboration_task(&state, &workspace_id, request, None).await?;
    let task = state
        .storage
        .create_collaboration_task(&workspace_id, &subject.user_id, payload)
        .await
        .map_err(map_storage_error)?;
    for (kind, target_id, note) in citations {
        // The same item twice in one request is one citation.
        match state
            .storage
            .add_task_reference(&task, &subject.user_id, &kind, &target_id, &note)
            .await
        {
            Ok(_) => {}
            Err(error)
                if matches!(
                    repomemo_domain::classify(&error),
                    Some((repomemo_domain::ErrorKind::Conflict, _))
                ) => {}
            Err(error) => return Err(map_storage_error(error)),
        }
    }
    notify_task_assignee(&state, &subject.user_id, &task).await;
    notify_mentions(
        &state,
        &subject.user_id,
        &workspace_id,
        MentionedIn::Task { title: &task.title },
        &task.description,
        "",
    )
    .await;
    record_workspace_activity(
        &state,
        &workspace_id,
        &subject.user_id,
        "task_created",
        "task",
        Some(&task.id),
        format!("Created task: {}.", task.title),
    )
    .await;
    Ok((StatusCode::CREATED, Json(task)))
}

/// An error from saving a task: the usual one, or a refusal that carries the task as it is and the change that was attempted.
pub(crate) enum TaskSaveError {
    Api(ApiError),
    Stale(Box<TaskConflict>),
}

impl From<ApiError> for TaskSaveError {
    fn from(error: ApiError) -> Self {
        Self::Api(error)
    }
}

impl axum::response::IntoResponse for TaskSaveError {
    fn into_response(self) -> axum::response::Response {
        match self {
            Self::Api(error) => error.into_response(),
            Self::Stale(conflict) => (StatusCode::CONFLICT, Json(*conflict)).into_response(),
        }
    }
}

/// Saves a task. A save from an older version is refused with the task as it is now and the change that was attempted.
pub(crate) async fn save_task(
    state: &AppState,
    task_id: &str,
    payload: NewCollaborationTask,
    attempted: TaskAttempt,
) -> Result<CollaborationTask, TaskSaveError> {
    match state
        .storage
        .update_collaboration_task(task_id, payload)
        .await
        .map_err(map_storage_error)?
    {
        TaskUpdate::Saved(task) => Ok(*task),
        TaskUpdate::Stale(now) => Err(TaskSaveError::Stale(Box::new(TaskConflict {
            error: TaskConflictError {
                code: "conflict".to_owned(),
                message: format!(
                    "{} was changed by someone else (now at version {}). Your change is returned with it so nothing is lost.",
                    now.key, now.version
                ),
            },
            current: *now,
            attempted,
        }))),
    }
}

/// Whether a request comes from the web or desktop app (`X-RepoMemo-Client`), as opposed to a script.
fn from_the_app(headers: &HeaderMap) -> bool {
    headers
        .get("x-repomemo-client")
        .and_then(|value| value.to_str().ok())
        .is_some_and(|value| value.eq_ignore_ascii_case("web") || value.eq_ignore_ascii_case("desktop"))
}

pub(crate) async fn update_collaboration_task(
    subject: AuthenticatedSubject,
    State(state): State<AppState>,
    Path(task_id): Path<String>,
    headers: HeaderMap,
    Json(request): Json<SaveCollaborationTaskRequest>,
) -> Result<Json<CollaborationTask>, TaskSaveError> {
    // The app always knows the version it shows, so a save without one would overwrite unseen work (V0.11.430, report E4);
    // a token, and a script with a session, may still save without it.
    if subject.token.is_none() && request.expected_version.is_none() && from_the_app(&headers) {
        return Err(ApiError::new(
            StatusCode::PRECONDITION_REQUIRED,
            "version_required",
            "Send the version of the task you edited as expected_version.",
        )
        .into());
    }
    let current = state
        .storage
        .get_collaboration_task(&task_id)
        .await
        .map_err(map_storage_error)?;
    require_workspace_write(&state, &subject, &current.workspace_id).await?;
    let attempted = TaskAttempt {
        title: request.title.clone(),
        description: request.description.clone(),
        status: request.status.clone(),
        priority: request.priority.clone(),
        assignee_user_id: request.assignee_user_id.clone(),
        artifact_id: request.artifact_id.clone(),
        project_id: request.project_id.clone(),
        milestone_id: request.milestone_id.clone(),
        parent_task_id: request.parent_task_id.clone(),
        due_at: request.due_at.clone(),
        state_id: request.state_id.clone(),
    };
    let payload = normalize_collaboration_task(&state, &current.workspace_id, request, Some(&current)).await?;
    let task = save_task(&state, &task_id, payload, attempted).await?;
    if current.assignee.as_ref().map(|member| member.id.as_str())
        != task.assignee.as_ref().map(|member| member.id.as_str())
    {
        notify_task_assignee(&state, &subject.user_id, &task).await;
    }
    // Only people this save adds are told, not everyone the description already named.
    notify_mentions(
        &state,
        &subject.user_id,
        &task.workspace_id,
        MentionedIn::Task { title: &task.title },
        &task.description,
        &current.description,
    )
    .await;
    record_workspace_activity(
        &state,
        &task.workspace_id,
        &subject.user_id,
        "task_updated",
        "task",
        Some(&task.id),
        if task.status == "done" && task.open_child_count > 0 {
            format!(
                "Updated task: {} (done, with {} unfinished sub-tasks).",
                task.title, task.open_child_count
            )
        } else {
            format!("Updated task: {} ({}).", task.title, task.status.replace('_', " "))
        },
    )
    .await;
    Ok(Json(task))
}

pub(crate) async fn delete_collaboration_task(
    subject: AuthenticatedSubject,
    State(state): State<AppState>,
    Path(task_id): Path<String>,
) -> Result<StatusCode, ApiError> {
    let task = state
        .storage
        .get_collaboration_task(&task_id)
        .await
        .map_err(map_storage_error)?;
    // Authors who are now viewers no longer change content, their own included.
    let role = require_workspace_write(&state, &subject, &task.workspace_id).await?;
    if task.created_by.id != subject.user_id && !matches!(role, WorkspaceRole::Owner | WorkspaceRole::Admin) {
        return Err(ApiError::forbidden());
    }
    state
        .storage
        .delete_collaboration_task(&task_id)
        .await
        .map_err(map_storage_error)?;
    record_workspace_activity(
        &state,
        &task.workspace_id,
        &subject.user_id,
        "task_deleted",
        "task",
        Some(&task.id),
        format!("Deleted task: {}.", task.title),
    )
    .await;
    Ok(StatusCode::NO_CONTENT)
}

pub(crate) async fn list_saved_searches(
    subject: AuthenticatedSubject,
    State(state): State<AppState>,
    Path(workspace_id): Path<String>,
) -> Result<Json<Vec<SavedSearch>>, ApiError> {
    require_workspace_read(&state, &subject, &workspace_id).await?;
    state
        .storage
        .list_visible_saved_searches(&workspace_id, &subject.user_id)
        .await
        .map(Json)
        .map_err(map_storage_error)
}

pub(crate) async fn create_saved_search(
    subject: AuthenticatedSubject,
    State(state): State<AppState>,
    Path(workspace_id): Path<String>,
    Json(request): Json<SaveSearchRequest>,
) -> Result<(StatusCode, Json<SavedSearch>), ApiError> {
    require_workspace_write(&state, &subject, &workspace_id).await?;
    let name = request.name.trim().to_owned();
    let query = request.query.trim().to_owned();
    let result_limit = request.result_limit.unwrap_or(20);
    if name.is_empty()
        || name.chars().count() > repomemo_domain::limits::NAME_CHARS
        || query.is_empty()
        || query.chars().count() > 500
        || !(1..=100).contains(&result_limit)
    {
        return Err(ApiError::bad_request(
            "Saved search needs a name, query, and a result limit between 1 and 100.",
        ));
    }
    refuse_hidden_characters(&name, "A saved search name")?;
    let saved = state
        .storage
        .create_saved_search(
            &workspace_id,
            &subject.user_id,
            NewSavedSearch {
                name,
                query,
                artifact_types: request.artifact_types,
                languages: request.languages,
                source_ids: request.source_ids,
                result_limit,
            },
        )
        .await
        .map_err(map_storage_error)?;
    record_workspace_activity(
        &state,
        &workspace_id,
        &subject.user_id,
        "saved_search_created",
        "saved_search",
        Some(&saved.id),
        format!("Saved retrieval workflow: {}.", saved.name),
    )
    .await;
    Ok((StatusCode::CREATED, Json(saved)))
}

pub(crate) async fn delete_saved_search(
    subject: AuthenticatedSubject,
    State(state): State<AppState>,
    Path(search_id): Path<String>,
) -> Result<StatusCode, ApiError> {
    let saved = state
        .storage
        .get_saved_search(&search_id)
        .await
        .map_err(map_storage_error)?;
    // Saved searches are shared; only their author or an administrator removes one.
    let role = require_workspace_write(&state, &subject, &saved.workspace_id).await?;
    if saved.created_by.id != subject.user_id && !matches!(role, WorkspaceRole::Owner | WorkspaceRole::Admin) {
        return Err(ApiError::forbidden());
    }
    state
        .storage
        .delete_saved_search(&search_id)
        .await
        .map_err(map_storage_error)?;
    Ok(StatusCode::NO_CONTENT)
}

pub(crate) async fn set_saved_search_sharing(
    subject: AuthenticatedSubject,
    State(state): State<AppState>,
    Path(search_id): Path<String>,
    Json(request): Json<ShareSavedSearchRequest>,
) -> Result<Json<SavedSearch>, ApiError> {
    let saved = state
        .storage
        .get_saved_search(&search_id)
        .await
        .map_err(map_storage_error)?;
    require_workspace_owner(&state, &subject, &saved.workspace_id).await?;
    state
        .storage
        .set_saved_search_sharing(&search_id, request.shared)
        .await
        .map(Json)
        .map_err(map_storage_error)
}

/// Turns the caller's own alert on a saved search on or off.
pub(crate) async fn set_search_alert(
    subject: AuthenticatedSubject,
    State(state): State<AppState>,
    Path(search_id): Path<String>,
    Json(request): Json<SearchAlertRequest>,
) -> Result<StatusCode, ApiError> {
    let saved = state
        .storage
        .get_saved_search(&search_id)
        .await
        .map_err(map_storage_error)?;
    require_workspace_read(&state, &subject, &saved.workspace_id).await?;
    if !saved.shared && saved.created_by.id != subject.user_id {
        return Err(ApiError::not_found("Saved search was not found."));
    }
    state
        .storage
        .set_search_alert(&search_id, &subject.user_id, request.on)
        .await
        .map_err(map_storage_error)?;
    Ok(StatusCode::NO_CONTENT)
}

/// The saved searches of a workspace the caller is told about.
pub(crate) async fn list_search_alerts(
    subject: AuthenticatedSubject,
    State(state): State<AppState>,
    Path(workspace_id): Path<String>,
) -> Result<Json<Vec<String>>, ApiError> {
    require_workspace_read(&state, &subject, &workspace_id).await?;
    let found = state.storage.alerted_searches(&workspace_id, &subject.user_id).await;
    Ok(Json(found.map_err(map_storage_error)?))
}

pub(crate) async fn list_task_checklist(
    subject: AuthenticatedSubject,
    State(state): State<AppState>,
    Path(task_id): Path<String>,
) -> Result<Json<Vec<TaskChecklistItem>>, ApiError> {
    let task = state
        .storage
        .get_collaboration_task(&task_id)
        .await
        .map_err(map_storage_error)?;
    require_workspace_read(&state, &subject, &task.workspace_id).await?;
    state
        .storage
        .list_task_checklist_items(&task_id)
        .await
        .map(Json)
        .map_err(map_storage_error)
}

pub(crate) async fn create_task_checklist_item(
    subject: AuthenticatedSubject,
    State(state): State<AppState>,
    Path(task_id): Path<String>,
    Json(request): Json<CreateChecklistItemRequest>,
) -> Result<(StatusCode, Json<TaskChecklistItem>), ApiError> {
    let task = state
        .storage
        .get_collaboration_task(&task_id)
        .await
        .map_err(map_storage_error)?;
    require_workspace_write(&state, &subject, &task.workspace_id).await?;
    let body = request.body.trim().to_owned();
    if body.is_empty() || body.chars().count() > 500 {
        return Err(ApiError::bad_request(
            "Checklist item must be between 1 and 500 characters.",
        ));
    }
    refuse_hidden_characters(&body, "A checklist item")?;
    let item = state
        .storage
        .create_task_checklist_item(
            &task_id,
            &task.workspace_id,
            &subject.user_id,
            NewTaskChecklistItem { body },
        )
        .await
        .map_err(map_storage_error)?;
    Ok((StatusCode::CREATED, Json(item)))
}

pub(crate) async fn toggle_task_checklist_item(
    subject: AuthenticatedSubject,
    State(state): State<AppState>,
    Path(item_id): Path<String>,
    Json(request): Json<ToggleChecklistItemRequest>,
) -> Result<Json<TaskChecklistItem>, ApiError> {
    let current = state
        .storage
        .get_task_checklist_item(&item_id)
        .await
        .map_err(map_storage_error)?;
    require_workspace_write(&state, &subject, &current.workspace_id).await?;
    state
        .storage
        .toggle_task_checklist_item(&item_id, &subject.user_id, request.completed)
        .await
        .map(Json)
        .map_err(map_storage_error)
}

pub(crate) async fn delete_task_checklist_item(
    subject: AuthenticatedSubject,
    State(state): State<AppState>,
    Path(item_id): Path<String>,
) -> Result<StatusCode, ApiError> {
    let current = state
        .storage
        .get_task_checklist_item(&item_id)
        .await
        .map_err(map_storage_error)?;
    require_workspace_write(&state, &subject, &current.workspace_id).await?;
    state
        .storage
        .delete_task_checklist_item(&item_id)
        .await
        .map_err(map_storage_error)?;
    Ok(StatusCode::NO_CONTENT)
}

/// A due date as the CSV import stores it: a date alone, or a time in UTC (V0.11.418). The value the task already holds is
/// kept as it is, so a task saved before the check can still be changed.
fn checked_due_at(value: Option<String>, current: Option<&str>) -> Result<Option<String>, ApiError> {
    let Some(value) = value.filter(|value| !value.trim().is_empty()) else {
        return Ok(None);
    };
    if current == Some(value.as_str()) {
        return Ok(Some(value));
    }
    crate::task_csv::normalize_due(&value).map(Some).ok_or_else(|| {
        ApiError::bad_request("Task due date must be a date (2026-12-10) or a time (2026-12-10T17:00:00Z).")
    })
}

pub(crate) async fn normalize_collaboration_task(
    state: &AppState,
    workspace_id: &str,
    request: SaveCollaborationTaskRequest,
    current: Option<&CollaborationTask>,
) -> Result<NewCollaborationTask, ApiError> {
    let current_project_id = current.and_then(|task| task.project_id.as_deref());
    let current_milestone_id = current.and_then(|task| task.milestone_id.as_deref());
    let title = request.title.trim().to_owned();
    let description = request.description.trim().to_owned();
    if title.is_empty() || title.chars().count() > repomemo_domain::limits::TASK_TITLE_CHARS {
        return Err(ApiError::bad_request(
            "Task title must be between 1 and 180 characters.",
        ));
    }
    // A title saved before V0.11.427 may be kept as it is.
    if current.is_none_or(|task| task.title != title) {
        refuse_hidden_characters(&title, "Task title")?;
    }
    if description.chars().count() > repomemo_domain::limits::BODY_CHARS {
        return Err(ApiError::bad_request(
            "Task description cannot exceed 5,000 characters.",
        ));
    }
    // A new task needs its title only; a save names what it saves.
    let or_new = |sent: &str, start: &str| match (sent.trim(), current) {
        ("", None) => start.to_owned(),
        (sent, _) => sent.to_owned(),
    };
    let priority = or_new(&request.priority, "medium");
    let (status, state_id) =
        crate::workflow::resolve_task_state(state, workspace_id, request.status.trim(), request.state_id.as_deref())
            .await?;
    let status = or_new(&status, "open");
    if !matches!(status.as_str(), "open" | "in_progress" | "blocked" | "done") {
        return Err(ApiError::bad_request(
            "Task status must be open, in_progress, blocked, or done.",
        ));
    }
    if !matches!(priority.as_str(), "low" | "medium" | "high" | "urgent") {
        return Err(ApiError::bad_request(
            "Task priority must be low, medium, high, or urgent.",
        ));
    }
    if let Some(user_id) = request.assignee_user_id.as_deref() {
        if state
            .storage
            .workspace_role_for_user(user_id, workspace_id)
            .await
            .map_err(map_storage_error)?
            .is_none()
        {
            return Err(ApiError::bad_request("Task assignee must be a workspace member."));
        }
    }
    if let Some(artifact_id) = request.artifact_id.as_deref() {
        let artifact = state
            .storage
            .get_artifact_summary(artifact_id)
            .await
            .map_err(map_storage_error)?;
        if artifact.workspace_id != workspace_id {
            return Err(ApiError::bad_request("Task evidence must belong to this workspace."));
        }
    }
    let due_at = checked_due_at(request.due_at, current.and_then(|task| task.due_at.as_deref()))?;
    // Left out keeps the project; an empty value removes it; anything else must be a project of this workspace.
    let project_id = match request.project_id.as_deref().map(str::trim) {
        None => None,
        Some("") => Some(None),
        Some(id) => {
            crate::projects::check_task_project(state, workspace_id, id, current_project_id).await?;
            Some(Some(id.to_owned()))
        }
    };
    // The task's milestone belongs to the project it ends up in; moving it to another project drops the milestone.
    let ends_in: Option<String> = match &project_id {
        None => current_project_id.map(str::to_owned),
        Some(project) => project.clone(),
    };
    let milestone_id = match request.milestone_id.as_deref().map(str::trim) {
        Some("") => Some(None),
        Some(id) => {
            crate::milestones::check_task_milestone(state, workspace_id, id, ends_in.as_deref()).await?;
            Some(Some(id.to_owned()))
        }
        None if project_id.is_some() && current_milestone_id.is_some() && ends_in.as_deref() != current_project_id => {
            Some(None)
        }
        None => None,
    };
    let parent_task_id = match request.parent_task_id.as_deref().map(str::trim) {
        None => None,
        Some("") => Some(None),
        Some(id) => {
            crate::task_hierarchy::check_task_parent(state, workspace_id, current.map(|task| task.id.as_str()), id)
                .await?;
            Some(Some(id.to_owned()))
        }
    };
    Ok(NewCollaborationTask {
        title,
        description,
        status,
        priority,
        state_id,
        assignee_user_id: request.assignee_user_id,
        artifact_id: request.artifact_id,
        project_id,
        milestone_id,
        parent_task_id,
        due_at,
        expected_version: request.expected_version,
    })
}

pub(crate) async fn list_artifact_comments(
    subject: AuthenticatedSubject,
    State(state): State<AppState>,
    Path(artifact_id): Path<String>,
    Query(page): Query<ListPage>,
) -> Result<(HeaderMap, Json<Vec<ArtifactComment>>), ApiError> {
    let artifact = state
        .storage
        .get_artifact_summary(&artifact_id)
        .await
        .map_err(map_storage_error)?;
    require_workspace_read(&state, &subject, &artifact.workspace_id).await?;
    let listed = state
        .storage
        .list_artifact_comments(&artifact_id)
        .await
        .map_err(map_storage_error)?;
    page.of(listed, |comment| &comment.id)
}

pub(crate) async fn create_artifact_comment(
    subject: AuthenticatedSubject,
    State(state): State<AppState>,
    Path(artifact_id): Path<String>,
    Json(request): Json<SaveArtifactCommentRequest>,
) -> Result<(StatusCode, Json<ArtifactComment>), ApiError> {
    let artifact = state
        .storage
        .get_artifact_summary(&artifact_id)
        .await
        .map_err(map_storage_error)?;
    require_workspace_write(&state, &subject, &artifact.workspace_id).await?;
    let body = validate_comment_body(&request.body)?;
    let comment = state
        .storage
        .create_artifact_comment(&artifact.workspace_id, &artifact_id, &subject.user_id, &body)
        .await
        .map_err(map_storage_error)?;
    notify_artifact_mentions(
        &state,
        &subject.user_id,
        &artifact.workspace_id,
        &artifact_id,
        &artifact.title,
        &body,
    )
    .await;
    record_workspace_activity(
        &state,
        &comment.workspace_id,
        &subject.user_id,
        "comment_added",
        "artifact",
        Some(&artifact_id),
        format!("Commented on evidence: {}.", artifact.title),
    )
    .await;
    Ok((StatusCode::CREATED, Json(comment)))
}

pub(crate) async fn update_artifact_comment(
    subject: AuthenticatedSubject,
    State(state): State<AppState>,
    Path(comment_id): Path<String>,
    Json(request): Json<SaveArtifactCommentRequest>,
) -> Result<Json<ArtifactComment>, ApiError> {
    let current = state
        .storage
        .get_artifact_comment(&comment_id)
        .await
        .map_err(map_storage_error)?;
    // Authors who are now viewers no longer change content, their own included.
    let role = require_workspace_write(&state, &subject, &current.workspace_id).await?;
    if current.author.id != subject.user_id && !matches!(role, WorkspaceRole::Owner | WorkspaceRole::Admin) {
        return Err(ApiError::forbidden());
    }
    let body = validate_comment_body(&request.body)?;
    let updated = state
        .storage
        .update_artifact_comment(&comment_id, &body)
        .await
        .map_err(map_storage_error)?;
    record_workspace_activity(
        &state,
        &updated.workspace_id,
        &subject.user_id,
        "comment_updated",
        "artifact",
        Some(&updated.artifact_id),
        "Updated an evidence comment.".to_owned(),
    )
    .await;
    Ok(Json(updated))
}

pub(crate) async fn delete_artifact_comment(
    subject: AuthenticatedSubject,
    State(state): State<AppState>,
    Path(comment_id): Path<String>,
) -> Result<StatusCode, ApiError> {
    let comment = state
        .storage
        .get_artifact_comment(&comment_id)
        .await
        .map_err(map_storage_error)?;
    // Authors who are now viewers no longer change content, their own included.
    let role = require_workspace_write(&state, &subject, &comment.workspace_id).await?;
    if comment.author.id != subject.user_id && !matches!(role, WorkspaceRole::Owner | WorkspaceRole::Admin) {
        return Err(ApiError::forbidden());
    }
    state
        .storage
        .delete_artifact_comment(&comment_id)
        .await
        .map_err(map_storage_error)?;
    record_workspace_activity(
        &state,
        &comment.workspace_id,
        &subject.user_id,
        "comment_deleted",
        "artifact",
        Some(&comment.artifact_id),
        "Removed an evidence comment.".to_owned(),
    )
    .await;
    Ok(StatusCode::NO_CONTENT)
}

/// Refuses control and text-direction characters in a title or a name (V0.11.427), as file titles and workspace names do.
pub(crate) fn refuse_hidden_characters(value: &str, field: &str) -> Result<(), ApiError> {
    if value.chars().any(repomemo_storage::is_hidden_character) {
        return Err(ApiError::bad_request(format!(
            "{field} must not contain control or text-direction characters."
        )));
    }
    Ok(())
}

pub(crate) fn validate_comment_body(body: &str) -> Result<String, ApiError> {
    let body = body.trim().to_owned();
    if body.is_empty() || body.chars().count() > repomemo_domain::limits::BODY_CHARS {
        return Err(ApiError::bad_request("Comment must be between 1 and 5,000 characters."));
    }
    Ok(body)
}

/// People suggested while typing `@` in a comment.
const MENTION_SUGGESTION_LIMIT: usize = 8;

#[derive(Debug, Deserialize)]
pub(crate) struct MentionSuggestionQuery {
    /// What was typed after the `@`.
    #[serde(default)]
    q: String,
}

/// Members of the workspace a comment can mention, best match first:
/// whose name or address starts with what was typed, then whose name has a
/// word that does, then whose name or address contains it. The person asking
/// is left out, and so is anyone without an address (an anonymized account).
pub(crate) fn rank_mention_candidates(
    members: &[WorkspaceMember],
    typed: &str,
    asking_user_id: &str,
) -> Vec<SharedUser> {
    let typed = typed.trim().trim_start_matches('@').to_lowercase();
    let mut ranked = members
        .iter()
        .filter(|member| member.user.id != asking_user_id)
        .filter_map(|member| {
            let email = member
                .user
                .email
                .as_deref()
                .filter(|email| !email.is_empty())?
                .to_lowercase();
            let name = member.user.display_name.to_lowercase();
            let local = email.split('@').next().unwrap_or_default().to_owned();
            let score = if typed.is_empty() {
                2
            } else if name.starts_with(&typed) || local.starts_with(&typed) || email.starts_with(&typed) {
                0
            } else if name.split_whitespace().any(|word| word.starts_with(&typed)) {
                1
            } else if name.contains(&typed) || email.contains(&typed) {
                2
            } else {
                return None;
            };
            Some((score, name, member.user.clone()))
        })
        .collect::<Vec<_>>();
    ranked.sort_by(|left, right| left.0.cmp(&right.0).then_with(|| left.1.cmp(&right.1)));
    ranked.into_iter().map(|(_, _, user)| user).collect()
}

/// Suggestions for an `@mention` in a comment: members of this workspace
/// only, for the people who can comment, a few at a time.
pub(crate) async fn suggest_mentions(
    subject: AuthenticatedSubject,
    State(state): State<AppState>,
    Path(workspace_id): Path<String>,
    Query(query): Query<MentionSuggestionQuery>,
) -> Result<Json<Vec<SharedUser>>, ApiError> {
    require_workspace_write(&state, &subject, &workspace_id).await?;
    let members = state
        .storage
        .list_workspace_members(&workspace_id)
        .await
        .map_err(map_storage_error)?;
    let mut suggestions = Vec::new();
    for user in rank_mention_candidates(&members, &query.q, &subject.user_id) {
        // Someone who is deactivated would never see the mention.
        if state.storage.is_deactivated(&user.id).await.unwrap_or(true) {
            continue;
        }
        suggestions.push(user);
        if suggestions.len() == MENTION_SUGGESTION_LIMIT {
            break;
        }
    }
    Ok(Json(suggestions))
}

/// A task by its identifier: `T-12`, `12` or its id. A guest gets the authorized view; a task that was deleted says so, and
/// one that never existed says that, so an old link is never a bare error.
pub(crate) async fn get_task_detail(
    subject: AuthenticatedSubject,
    State(state): State<AppState>,
    Path((workspace_id, task_ref)): Path<(String, String)>,
) -> Result<Json<TaskDetail>, ApiError> {
    require_workspace_read(&state, &subject, &workspace_id).await?;
    let reference = task_ref.trim();
    let number = reference
        .strip_prefix("T-")
        .or_else(|| reference.strip_prefix("t-"))
        .unwrap_or(reference)
        .parse::<i64>()
        .ok()
        .filter(|number| *number > 0);
    let task = match number {
        Some(number) => {
            let found = state
                .storage
                .find_collaboration_task_by_number(&workspace_id, number)
                .await
                .map_err(map_storage_error)?;
            match found {
                Some(task) => task,
                None => {
                    let deleted = state
                        .storage
                        .task_number_was_deleted(&workspace_id, number)
                        .await
                        .map_err(map_storage_error)?;
                    return Err(if deleted {
                        ApiError::gone(format!("Task T-{number} was deleted."))
                    } else {
                        ApiError::not_found(format!("There is no task T-{number} in this workspace."))
                    });
                }
            }
        }
        None => {
            let task = state
                .storage
                .get_collaboration_task(reference)
                .await
                .map_err(|_| ApiError::not_found("Task was not found."))?;
            if task.workspace_id != workspace_id {
                return Err(ApiError::not_found("Task was not found."));
            }
            task
        }
    };
    let checklist = state
        .storage
        .list_task_checklist_items(&task.id)
        .await
        .map_err(map_storage_error)?;
    let path = format!("/workspaces/{}/tasks/{}", task.workspace_id, task.key);
    let watch = state
        .storage
        .task_watch_mode(&task.id, &subject.user_id)
        .await
        .map_err(map_storage_error)?;
    let comment_count = state
        .storage
        .count_task_comments(&task.id)
        .await
        .map_err(map_storage_error)?;
    let references = state
        .storage
        .list_task_references(&task.id)
        .await
        .map_err(map_storage_error)?;
    let children = state
        .storage
        .list_child_tasks(&task.id)
        .await
        .map_err(map_storage_error)?;
    let dependencies = crate::task_dependencies::load_dependencies(&state, &task.id).await?;
    Ok(Json(TaskDetail {
        task,
        checklist,
        path,
        watch,
        comment_count,
        references,
        children,
        dependencies,
    }))
}

#[cfg(test)]
mod due_tests {
    use super::checked_due_at;

    #[test]
    fn a_due_date_is_a_date_or_a_time() {
        let checked = |value: &str| checked_due_at(Some(value.to_owned()), None).ok().flatten();
        assert_eq!(checked("2026-12-10").as_deref(), Some("2026-12-10"));
        assert_eq!(
            checked("2026-12-10T17:00:00Z").as_deref(),
            Some("2026-12-10T17:00:00+00:00")
        );
        assert_eq!(checked(" "), None);
        for wrong in ["tomorrow", "2026-13-45", "10/12/2026"] {
            assert!(
                checked_due_at(Some(wrong.to_owned()), None).is_err(),
                "{wrong} was accepted"
            );
        }
        // A value stored before the check stays, so the task can still be saved.
        assert_eq!(
            checked_due_at(Some("soon".to_owned()), Some("soon"))
                .unwrap()
                .as_deref(),
            Some("soon")
        );
    }
}

#[cfg(test)]
mod mention_tests {
    use super::*;
    use repomemo_domain::WorkspaceRole;

    fn member(id: &str, name: &str, email: Option<&str>) -> WorkspaceMember {
        WorkspaceMember {
            user: SharedUser {
                id: id.to_owned(),
                display_name: name.to_owned(),
                email: email.map(str::to_owned),
            },
            role: WorkspaceRole::Member,
            joined_at: String::new(),
            updated_at: String::new(),
        }
    }

    fn names(users: &[SharedUser]) -> Vec<&str> {
        users.iter().map(|user| user.display_name.as_str()).collect()
    }

    #[test]
    fn what_is_typed_ranks_names_then_words_then_anywhere() {
        let members = [
            member("1", "Grace Hopper", Some("grace@example.com")),
            member("2", "Ada Lovelace", Some("ada@example.com")),
            member("3", "Margaret Hamilton", Some("mh@example.com")),
            member("4", "Gracie Allen", Some("allen@example.com")),
        ];
        // "gra": two names start with it, nobody else matches.
        assert_eq!(
            names(&rank_mention_candidates(&members, "gra", "")),
            ["Grace Hopper", "Gracie Allen"]
        );
        // A later word of the name, and the address.
        assert_eq!(
            names(&rank_mention_candidates(&members, "ham", "")),
            ["Margaret Hamilton"]
        );
        assert_eq!(
            names(&rank_mention_candidates(&members, "@MH", "")),
            ["Margaret Hamilton"]
        );
        // Anywhere in the name or address, last.
        assert_eq!(
            names(&rank_mention_candidates(&members, "ace", "")),
            ["Ada Lovelace", "Grace Hopper"]
        );
        // Nothing typed yet: everyone, by name.
        assert_eq!(
            names(&rank_mention_candidates(&members, "", "")),
            ["Ada Lovelace", "Grace Hopper", "Gracie Allen", "Margaret Hamilton"]
        );
    }

    #[test]
    fn a_name_that_starts_with_it_comes_before_a_later_word_and_before_an_inner_match() {
        let members = [
            member("1", "Anna Karamazov", Some("anna@example.com")),
            member("2", "Thomas Mann", Some("tmann@example.com")),
            member("3", "Max Planck", Some("max@example.com")),
            member("4", "Samantha Reed", Some("sreed@example.com")),
        ];
        assert_eq!(
            names(&rank_mention_candidates(&members, "ma", "")),
            ["Max Planck", "Thomas Mann", "Anna Karamazov", "Samantha Reed"]
        );
    }

    #[test]
    fn the_asker_and_people_without_an_address_are_never_suggested() {
        let members = [
            member("1", "Ada Lovelace", Some("ada@example.com")),
            member("2", "Former member", None),
            member("3", "Adam Smith", Some("adam@example.com")),
        ];
        assert_eq!(names(&rank_mention_candidates(&members, "ad", "1")), ["Adam Smith"]);
        assert!(names(&rank_mention_candidates(&members, "former", "")).is_empty());
    }
}
