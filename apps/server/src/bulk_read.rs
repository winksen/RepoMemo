//! Several things of a workspace in one request (V0.12.176), for a client that holds their ids: a page of links, or the changes a
//! follower was told of (V0.12.177), which is here too.

use std::collections::HashMap;

use crate::*;

/// The most ids of one request, all kinds together.
const MAX_IDS: usize = 200;

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct BulkReadRequest {
    #[serde(default)]
    pub(crate) files: Vec<String>,
    #[serde(default)]
    pub(crate) memory_cards: Vec<String>,
    #[serde(default)]
    pub(crate) tasks: Vec<String>,
}

#[derive(Debug, Serialize)]
pub(crate) struct BulkReadResponse {
    /// Each kind in the order its ids were sent.
    pub(crate) files: Vec<ArtifactSummary>,
    pub(crate) memory_cards: Vec<MemoryCardSummary>,
    pub(crate) tasks: Vec<CollaborationTask>,
    /// The ids that are not in this workspace, or no longer.
    pub(crate) missing: Vec<String>,
}

/// `found` in the order of `ids`, each once; an id that was not found goes to `missing`.
fn in_order<T>(ids: &[String], found: Vec<T>, id: impl Fn(&T) -> &String, missing: &mut Vec<String>) -> Vec<T> {
    let mut found: HashMap<String, T> = found.into_iter().map(|item| (id(&item).clone(), item)).collect();
    let mut seen = std::collections::HashSet::new();
    let mut ordered = Vec::with_capacity(found.len());
    for wanted in ids.iter().filter(|wanted| seen.insert(wanted.as_str())) {
        match found.remove(wanted) {
            Some(item) => ordered.push(item),
            None => missing.push(wanted.clone()),
        }
    }
    ordered
}

/// Reads up to 200 files, memory cards and tasks of a workspace by their ids.
pub(crate) async fn bulk_read(
    ReadingSubject(subject): ReadingSubject,
    State(state): State<AppState>,
    Path(workspace_id): Path<String>,
    Json(request): Json<BulkReadRequest>,
) -> Result<Json<BulkReadResponse>, ApiError> {
    require_workspace_read(&state, &subject, &workspace_id).await?;
    if request.files.len() + request.memory_cards.len() + request.tasks.len() > MAX_IDS {
        return Err(ApiError::bad_request(format!(
            "Ask for at most {MAX_IDS} ids at a time."
        )));
    }
    let storage = &state.storage;
    let files = storage
        .artifacts_by_ids(&workspace_id, &request.files)
        .await
        .map_err(map_storage_error)?;
    let memory_cards = storage
        .memory_cards_by_ids(&workspace_id, &request.memory_cards)
        .await
        .map_err(map_storage_error)?;
    let tasks = storage
        .collaboration_tasks_by_ids(&workspace_id, &request.tasks)
        .await
        .map_err(map_storage_error)?;
    let mut missing = Vec::new();
    Ok(Json(BulkReadResponse {
        files: in_order(&request.files, files, |file| &file.id, &mut missing),
        memory_cards: in_order(&request.memory_cards, memory_cards, |card| &card.id, &mut missing),
        tasks: in_order(&request.tasks, tasks, |task| &task.id, &mut missing),
        missing,
    }))
}

#[derive(Debug, Deserialize)]
pub(crate) struct ChangesQuery {
    /// The `cursor` of the last answer; without it the list starts with everything there is.
    #[serde(default)]
    pub(crate) cursor: Option<String>,
    /// Changes in an answer, 1 to 1,000 (the default is 500).
    #[serde(default)]
    pub(crate) limit: Option<i64>,
}

/// What changed in a workspace since a cursor: files, memory cards, tasks and projects, each once with its last change, and what
/// was removed.
pub(crate) async fn workspace_changes(
    subject: AuthenticatedSubject,
    State(state): State<AppState>,
    Path(workspace_id): Path<String>,
    Query(query): Query<ChangesQuery>,
) -> Result<Json<repomemo_domain::WorkspaceChanges>, ApiError> {
    require_workspace_read(&state, &subject, &workspace_id).await?;
    state
        .storage
        .workspace_changes(
            &workspace_id,
            query.cursor.as_deref(),
            query.limit.unwrap_or(500).clamp(1, 1_000),
        )
        .await
        .map(Json)
        .map_err(map_storage_error)
}
