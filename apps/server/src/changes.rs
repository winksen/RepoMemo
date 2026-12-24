//! Partial updates (V0.12.175): `PATCH` takes only the fields to change of a task, a memory card, a project or a file. What is left out
//! is filled in from what is there, and the save then goes the way of the full one (`PUT`), so every rule holds the same.

use std::marker::PhantomData;

use serde::de::DeserializeOwned;
use serde_json::{Map, Value};

use crate::*;

/// The fields of `T` to change, as they were sent; `null` empties a field that may be empty.
#[derive(Debug, Deserialize)]
#[serde(transparent)]
pub(crate) struct Changes<T> {
    fields: Map<String, Value>,
    #[serde(skip)]
    whole: PhantomData<T>,
}

impl<T: DeserializeOwned> Changes<T> {
    /// The changes on top of `current`, which names every field that may be changed. A field it does not have is refused: a
    /// misspelt name would otherwise change nothing and say nothing.
    fn over(self, mut current: Value) -> Result<T, ApiError> {
        if self.fields.is_empty() {
            return Err(ApiError::bad_request("Send at least one field to change."));
        }
        for (name, value) in self.fields {
            let Some(field) = current.get_mut(&name) else {
                return Err(ApiError::bad_request(format!(
                    "There is no field {name} to change here."
                )));
            };
            *field = value;
        }
        serde_json::from_value(current)
            .map_err(|error| ApiError::bad_request(format!("The changes do not fit: {error}.")))
    }

    fn names(&self, field: &str) -> bool {
        self.fields.contains_key(field)
    }
}

/// Changes the fields sent of a task and keeps the others. Without `expected_version`, a save by somebody else in the same
/// moment is answered 409 rather than overwritten.
pub(crate) async fn change_task(
    subject: AuthenticatedSubject,
    State(state): State<AppState>,
    Path(task_id): Path<String>,
    headers: HeaderMap,
    Json(mut changes): Json<Changes<SaveCollaborationTaskRequest>>,
) -> Result<Json<CollaborationTask>, TaskSaveError> {
    let task = state
        .storage
        .get_collaboration_task(&task_id)
        .await
        .map_err(map_storage_error)?;
    require_workspace_write(&state, &subject, &task.workspace_id).await?;
    // In a full save a missing value keeps these three and an empty one removes them.
    for name in ["project_id", "milestone_id", "parent_task_id"] {
        if let Some(value) = changes.fields.get_mut(name).filter(|value| value.is_null()) {
            *value = json!("");
        }
    }
    // The status and the state name each other, so a change of one does not send the old other one along.
    let state_id = (!changes.names("status")).then_some(task.state_id);
    let status = if changes.names("state_id") {
        String::new()
    } else {
        task.status
    };
    let request = changes.over(json!({
        "title": task.title,
        "description": task.description,
        "status": status,
        "state_id": state_id,
        "priority": task.priority,
        "assignee_user_id": task.assignee.map(|person| person.id),
        "artifact_id": task.artifact_id,
        "project_id": null,
        "milestone_id": null,
        "parent_task_id": null,
        "due_at": task.due_at,
        "expected_version": task.version,
    }))?;
    update_collaboration_task(subject, State(state), Path(task_id), headers, Json(request)).await
}

/// Changes the fields sent of a memory card and keeps the others, its evidence too unless `citations` is sent.
pub(crate) async fn change_memory_card(
    subject: AuthenticatedSubject,
    State(state): State<AppState>,
    Path(card_id): Path<String>,
    Json(changes): Json<Changes<UpdateMemoryCardBody>>,
) -> Result<Json<MemoryCard>, ApiError> {
    let current = state
        .core
        .get_memory_card(card_id.clone())
        .await
        .map_err(map_core_error)?;
    require_workspace_write(&state, &subject, &current.card.workspace_id).await?;
    let request = changes.over(json!({
        "title": current.card.title,
        "body_markdown": current.card.body_markdown,
        "source": current.card.source,
        "confidence": current.card.confidence,
        "citations": null,
        "expected_revision": current.revision,
    }))?;
    update_memory_card(subject, State(state), Path(card_id), Json(request)).await
}

/// Changes the fields sent of a project and keeps the others.
pub(crate) async fn change_project(
    subject: AuthenticatedSubject,
    State(state): State<AppState>,
    Path(project_id): Path<String>,
    Json(changes): Json<Changes<SaveProjectRequest>>,
) -> Result<Json<repomemo_domain::Project>, ApiError> {
    let project = state
        .storage
        .get_project(&project_id)
        .await
        .map_err(map_storage_error)?;
    require_workspace_write(&state, &subject, &project.workspace_id).await?;
    let request = changes.over(json!({
        "name": project.name,
        "goal": project.goal,
        "status": project.status,
        "owner_user_id": project.owner.map(|person| person.id),
        "target_date": project.target_date,
    }))?;
    projects::update_project(subject, State(state), Path(project_id), Json(request)).await
}

/// What `PATCH` changes of a file; its text is changed by adding a version.
#[derive(Debug, Deserialize)]
pub(crate) struct ArtifactFields {
    pub(crate) title: String,
    /// The folder the file is in; `null` for the top level.
    pub(crate) folder_id: Option<String>,
}

/// Renames a file, moves it to a folder, or both.
pub(crate) async fn change_artifact(
    subject: AuthenticatedSubject,
    State(state): State<AppState>,
    Path(artifact_id): Path<String>,
    Json(changes): Json<Changes<ArtifactFields>>,
) -> Result<Json<ArtifactSummary>, ApiError> {
    let current = state
        .storage
        .get_artifact_summary(&artifact_id)
        .await
        .map_err(map_storage_error)?;
    require_workspace_write(&state, &subject, &current.workspace_id).await?;
    let (renames, moves) = (changes.names("title"), changes.names("folder_id"));
    let wanted = changes.over(json!({ "title": current.title, "folder_id": null }))?;
    if moves {
        // Checked first, so that a folder that is not there leaves the title alone as well.
        validate_folder(&state, &current.workspace_id, wanted.folder_id.as_deref()).await?;
    }
    let mut file = current;
    if renames {
        let request = Json(UpdateArtifactRequest { title: wanted.title });
        Json(file) = update_artifact(
            subject.clone(),
            State(state.clone()),
            Path(artifact_id.clone()),
            request,
        )
        .await?;
    }
    if moves {
        let request = Json(MoveArtifactRequest {
            folder_id: wanted.folder_id,
        });
        let _ = move_artifact(subject, State(state.clone()), Path(artifact_id.clone()), request).await?;
        file = state
            .storage
            .get_artifact_summary(&artifact_id)
            .await
            .map_err(map_storage_error)?;
    }
    Ok(Json(file))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn changes_keep_what_they_do_not_name_and_refuse_what_is_not_there() {
        let current = || json!({ "title": "Before", "folder_id": "f1" });
        let changes = |value: Value| serde_json::from_value::<Changes<ArtifactFields>>(value).unwrap();
        let renamed = changes(json!({ "title": "After" })).over(current()).unwrap();
        assert_eq!(
            (renamed.title.as_str(), renamed.folder_id.as_deref()),
            ("After", Some("f1"))
        );
        let moved = changes(json!({ "folder_id": null })).over(current()).unwrap();
        assert_eq!((moved.title.as_str(), moved.folder_id), ("Before", None));
        for refused in [json!({}), json!({ "titel": "After" }), json!({ "title": 5 })] {
            assert!(changes(refused).over(current()).is_err());
        }
    }
}
