use crate::*;
use serde_json::Value;

pub(crate) async fn create_workspace(
    subject: AuthenticatedSubject,
    State(state): State<AppState>,
    Json(request): Json<CreateWorkspaceRequest>,
) -> Result<(StatusCode, Json<SharedWorkspace>), ApiError> {
    crate::verification::require_verified(&state, &subject.user_id).await?;
    // A template this server does not have is refused before anything is made.
    let setup = match request.template_id.as_deref() {
        None => None,
        Some(id) => Some(
            state
                .core
                .workspace_starter(id)
                .filter(|_| state.core.template_allowed(id, Some(&request.organization_id)))
                .ok_or_else(|| ApiError::bad_request("That template was not found."))?,
        ),
    };
    let restricted = parse_access_policy(request.access_policy.as_deref())?;
    quotas::check_new_workspace(&state, &subject).await?;
    let starter_instructions = request
        .template_id
        .as_deref()
        .and_then(|id| state.core.starter_instructions(id));
    let starter_playbooks = request
        .template_id
        .as_deref()
        .map(|id| state.core.starter_playbooks(id))
        .unwrap_or_default();
    let workspace = state
        .storage
        .create_shared_workspace_with_policy(
            &subject.user_id,
            &request.organization_id,
            &request.name,
            setup.as_ref(),
            restricted,
        )
        .await
        .map_err(map_storage_error)?;
    // A template may ship the team's first instructions for CAIRN as a note at the root (V0.9.49). Made after the workspace, so a
    // failure leaves a workspace without the note, never without the workspace.
    if let Some(text) = starter_instructions {
        let made = state
            .core
            .import_text(
                workspace.workspace.id.clone(),
                "CAIRN.md".to_owned(),
                text,
                Some("Note".to_owned()),
            )
            .await;
        match made {
            Ok(note) => {
                if let Err(error) = state.core.index_artifact(note.id).await {
                    tracing::warn!(error = %format!("{error:#}"), "The CAIRN.md of a new workspace could not be indexed");
                }
            }
            Err(error) => {
                tracing::warn!(error = %format!("{error:#}"), "The CAIRN.md of a new workspace could not be made");
            }
        }
    }
    // A template may ship playbooks for CAIRN as notes in a Playbooks folder (V0.9.54). They start unverified, so CAIRN offers none of
    // them until a writer has read and verified it.
    if !starter_playbooks.is_empty() {
        match state
            .storage
            .create_folder(&workspace.workspace.id, None, "Playbooks", Some(&subject.user_id))
            .await
        {
            Ok(folder) => {
                for (file_name, text) in starter_playbooks {
                    match state
                        .core
                        .import_text(workspace.workspace.id.clone(), file_name, text, Some("Note".to_owned()))
                        .await
                    {
                        Ok(note) => {
                            let _ = state.storage.move_artifact_to_folder(&note.id, Some(&folder.id)).await;
                            if let Err(error) = state.core.index_artifact(note.id).await {
                                tracing::warn!(error = %format!("{error:#}"), "A starting playbook could not be indexed");
                            }
                        }
                        Err(error) => {
                            tracing::warn!(error = %format!("{error:#}"), "A starting playbook could not be made");
                        }
                    }
                }
            }
            Err(error) => {
                tracing::warn!(error = %format!("{error:#}"), "The Playbooks folder of a new workspace could not be made");
            }
        }
    }
    Ok((StatusCode::CREATED, Json(workspace)))
}

fn parse_access_policy(value: Option<&str>) -> Result<bool, ApiError> {
    match value.map(str::trim) {
        None | Some("") | Some("shared") => Ok(false),
        Some("restricted") => Ok(true),
        Some(_) => Err(ApiError::bad_request("The access policy must be shared or restricted.")),
    }
}

#[derive(Deserialize)]
pub(crate) struct AccessPolicyRequest {
    policy: String,
}

/// Who joins this workspace without being asked, for anyone who can open it.
pub(crate) async fn get_access_policy(
    subject: AuthenticatedSubject,
    State(state): State<AppState>,
    Path(workspace_id): Path<String>,
) -> Result<Json<Value>, ApiError> {
    require_workspace_read(&state, &subject, &workspace_id).await?;
    let policy = state
        .storage
        .workspace_access_policy(&workspace_id)
        .await
        .map_err(map_storage_error)?
        .unwrap_or_else(|| "shared".into());
    Ok(Json(json!({"policy":policy})))
}

/// Who can open the workspace and why: each membership with its origin, and the system administrators who can
/// open it without one. For administrators of the workspace.
pub(crate) async fn effective_access(
    subject: AuthenticatedSubject,
    State(state): State<AppState>,
    Path(workspace_id): Path<String>,
) -> Result<Json<Value>, ApiError> {
    require_workspace_admin(&state, &subject, &workspace_id).await?;
    let mut access = state
        .storage
        .workspace_effective_access(&workspace_id)
        .await
        .map_err(map_storage_error)?;
    access["policy"] = json!(state
        .storage
        .workspace_access_policy(&workspace_id)
        .await
        .map_err(map_storage_error)?
        .unwrap_or_else(|| "shared".into()));
    Ok(Json(access))
}

/// What a policy change would do, before it is made.
pub(crate) async fn preview_access_policy(
    subject: AuthenticatedSubject,
    State(state): State<AppState>,
    Path(workspace_id): Path<String>,
    Json(request): Json<AccessPolicyRequest>,
) -> Result<Json<Value>, ApiError> {
    require_workspace_admin(&state, &subject, &workspace_id).await?;
    let restricted = parse_access_policy(Some(&request.policy))?;
    Ok(Json(
        state
            .storage
            .preview_workspace_access_policy(&workspace_id, restricted)
            .await
            .map_err(map_storage_error)?,
    ))
}

/// Only the owner chooses the policy (a system administrator who is not the owner acts as an administrator here and is
/// refused, see the access matrix test). No one is added or
/// removed by the change itself.
pub(crate) async fn set_access_policy(
    SessionSubject(subject): SessionSubject,
    State(state): State<AppState>,
    Path(workspace_id): Path<String>,
    Json(request): Json<AccessPolicyRequest>,
) -> Result<Json<Value>, ApiError> {
    require_workspace_owner(&state, &subject, &workspace_id).await?;
    let restricted = parse_access_policy(Some(&request.policy))?;
    if request.policy.trim().is_empty() {
        return Err(ApiError::bad_request("The access policy must be shared or restricted."));
    }
    let changed = state
        .storage
        .set_workspace_access_policy(&workspace_id, restricted)
        .await
        .map_err(map_storage_error)?;
    if changed {
        let word = if restricted { "restricted" } else { "shared" };
        record_workspace_activity(
            &state,
            &workspace_id,
            &subject.user_id,
            "access_policy_changed",
            "workspace",
            Some(&workspace_id),
            format!("Made the workspace {word}."),
        )
        .await;
        crate::system::audit(
            &state,
            &subject,
            "workspace_access_policy_changed",
            format!("Workspace {workspace_id} is now {word}."),
        )
        .await;
    }
    Ok(Json(json!({"policy":if restricted {"restricted"} else {"shared"}})))
}

/// The caller's workspaces; every workspace for a system administrator.
pub(crate) async fn list_workspaces(
    subject: AuthenticatedSubject,
    State(state): State<AppState>,
) -> Result<Json<Vec<SharedWorkspace>>, ApiError> {
    let workspaces = if subject.is_system_admin {
        state
            .storage
            .list_shared_workspaces_for_system_admin(&subject.user_id)
            .await
    } else {
        state.storage.list_shared_workspaces_for_user(&subject.user_id).await
    };
    workspaces
        .map(|mut list| {
            list.retain(|entry| subject.token_reaches(&entry.workspace.id));
            Json(list)
        })
        .map_err(ApiError::internal)
}

/// How many days of stored files the dashboard returns: twice the longest period its charts can show (90 days), so a period is set beside the one before it.
const DASHBOARD_DAYS: i64 = 180;

/// The figures the dashboard shows for every workspace the caller can open,
/// in one request (the page used to ask for each workspace's metrics).
pub(crate) async fn dashboard(
    subject: AuthenticatedSubject,
    State(state): State<AppState>,
) -> Result<Json<DashboardResponse>, ApiError> {
    consume_heavy_quota(&state, &subject)?;
    let started = std::time::Instant::now();
    let workspaces = if subject.is_system_admin {
        state
            .storage
            .list_shared_workspaces_for_system_admin(&subject.user_id)
            .await
    } else {
        state.storage.list_shared_workspaces_for_user(&subject.user_id).await
    }
    .map_err(ApiError::internal)?;
    let workspaces: Vec<_> = workspaces
        .into_iter()
        .filter(|entry| subject.token_reaches(&entry.workspace.id))
        .collect();
    let ids = workspaces
        .iter()
        .map(|entry| entry.workspace.id.clone())
        .collect::<Vec<_>>();
    let counts = state.storage.dashboard_counts(&ids).await.map_err(map_storage_error)?;
    // The template of each workspace comes from the settings that were listed with it: no read for each. A headline
    // that needs a count beyond the three is counted once for all the workspaces that name it.
    let templates = workspaces
        .iter()
        .map(|entry| {
            (
                entry.workspace.id.clone(),
                state.core.effective_template_of(&entry.workspace),
            )
        })
        .collect::<std::collections::HashMap<_, _>>();
    let headline_of = |workspace_id: &str| {
        templates
            .get(workspace_id)
            .and_then(|effective| effective.template.overview_headline())
    };
    let mut extra = std::collections::HashMap::new();
    for (card, what) in [
        ("code_symbols", repomemo_storage::DashboardCount::Symbols),
        ("sources", repomemo_storage::DashboardCount::Sources),
    ] {
        let wanting = ids
            .iter()
            .filter(|id| headline_of(id).as_deref() == Some(card))
            .cloned()
            .collect::<Vec<_>>();
        if !wanting.is_empty() {
            extra.insert(
                card,
                state
                    .storage
                    .dashboard_count(what, &wanting)
                    .await
                    .map_err(map_storage_error)?,
            );
        }
    }
    // Two periods of 90 days, so the page can set any period it offers (7, 30 or 90 days) beside the one before it.
    let since_day = (chrono::Utc::now() - chrono::Duration::days(DASHBOARD_DAYS - 1))
        .format("%Y-%m-%d")
        .to_string();
    let mut evidence_days = state
        .storage
        .dashboard_evidence_days(&ids, &since_day)
        .await
        .map_err(map_storage_error)?;
    let done_since = (chrono::Utc::now() - chrono::Duration::days(30)).to_rfc3339();
    let mut breakdowns = state
        .storage
        .dashboard_breakdown(&ids, &done_since)
        .await
        .map_err(map_storage_error)?;
    record_timing("dashboard", "all", started, ids.len());
    Ok(Json(DashboardResponse {
        workspaces: counts
            .into_iter()
            .map(|counts| {
                let template = templates
                    .get(&counts.workspace_id)
                    .filter(|effective| effective.template.id() != repomemo_templates::GENERAL_ID)
                    .map(|effective| DashboardTemplate {
                        id: effective.template.id().to_owned(),
                        name: effective.template.meta.name.clone(),
                        headline: headline_of(&counts.workspace_id).and_then(|card| {
                            let value = match card.as_str() {
                                "memory_cards" => counts.memory_cards,
                                "active_tasks" => counts.active_tasks,
                                other => extra.get(other)?.get(&counts.workspace_id).copied().unwrap_or(0),
                            };
                            Some(DashboardHeadline { card, value })
                        }),
                    });
                let evidence_by_day = evidence_days
                    .remove(&counts.workspace_id)
                    .unwrap_or_default()
                    .into_iter()
                    .map(|(day, count, bytes)| DashboardDay { day, count, bytes })
                    .collect();
                let breakdown = breakdowns.remove(&counts.workspace_id).unwrap_or_default();
                DashboardWorkspace {
                    breakdown,
                    workspace_id: counts.workspace_id,
                    artifact_count: counts.artifacts,
                    active_task_count: counts.active_tasks,
                    memory_card_count: counts.memory_cards,
                    artifact_bytes: counts.artifact_bytes,
                    evidence_by_day,
                    template,
                }
            })
            .collect(),
    }))
}

pub(crate) async fn update_workspace(
    ManagingSubject(subject): ManagingSubject,
    State(state): State<AppState>,
    Path(workspace_id): Path<String>,
    Json(request): Json<UpdateWorkspaceRequest>,
) -> Result<Json<Workspace>, ApiError> {
    require_workspace_owner(&state, &subject, &workspace_id).await?;
    let workspace = state
        .core
        .update_workspace_name(workspace_id.clone(), request.name)
        .await
        .map_err(map_core_error)?;
    record_workspace_activity(
        &state,
        &workspace_id,
        &subject.user_id,
        "workspace_updated",
        "workspace",
        Some(&workspace_id),
        format!("Renamed the workspace to {}.", workspace.name),
    )
    .await;
    Ok(Json(workspace))
}

/// Key of the workspace icon in the workspace settings object.
const ICON_SETTING: &str = "icon";
const MAX_ICON_KEY_LENGTH: usize = 40;

#[derive(Debug, serde::Serialize)]
pub(crate) struct WorkspaceIconResponse {
    icon: Option<String>,
}

/// Chooses the icon shown for the workspace. Administrators and owners may
/// change it. The client owns the set of icons, so the server only checks that
/// the key is a short slug; a key the client does not know shows the default.
pub(crate) async fn update_workspace_icon(
    ManagingSubject(subject): ManagingSubject,
    State(state): State<AppState>,
    Path(workspace_id): Path<String>,
    Json(request): Json<UpdateWorkspaceIconRequest>,
) -> Result<Json<WorkspaceIconResponse>, ApiError> {
    require_workspace_admin(&state, &subject, &workspace_id).await?;
    let icon = request
        .icon
        .map(|icon| icon.trim().to_owned())
        .filter(|icon| !icon.is_empty());
    if let Some(icon) = &icon {
        let is_slug = icon.len() <= MAX_ICON_KEY_LENGTH
            && icon
                .chars()
                .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-');
        if !is_slug {
            return Err(ApiError::bad_request("That workspace icon is not valid."));
        }
    }
    state
        .storage
        .set_workspace_setting(&workspace_id, ICON_SETTING, serde_json::json!(icon))
        .await
        .map_err(map_storage_error)?;
    record_workspace_activity(
        &state,
        &workspace_id,
        &subject.user_id,
        "workspace_icon_updated",
        "workspace",
        Some(&workspace_id),
        if icon.is_some() {
            "Changed the workspace icon.".to_owned()
        } else {
            "Reset the workspace icon to the default.".to_owned()
        },
    )
    .await;
    Ok(Json(WorkspaceIconResponse { icon }))
}

/// Key of the workspace colour in the workspace settings object.
const COLOR_SETTING: &str = "color";

#[derive(Debug, serde::Serialize)]
pub(crate) struct WorkspaceColorResponse {
    color: Option<String>,
}

/// Chooses the main colour of the workspace, applied to its highlights. Administrators and owners may change it. Like
/// the icon, the client owns the set of colours: the server only checks that the key is a short slug, and a key the
/// client does not know shows the default colour.
pub(crate) async fn update_workspace_color(
    ManagingSubject(subject): ManagingSubject,
    State(state): State<AppState>,
    Path(workspace_id): Path<String>,
    Json(request): Json<UpdateWorkspaceColorRequest>,
) -> Result<Json<WorkspaceColorResponse>, ApiError> {
    require_workspace_admin(&state, &subject, &workspace_id).await?;
    let color = request
        .color
        .map(|color| color.trim().to_owned())
        .filter(|color| !color.is_empty());
    if let Some(color) = &color {
        let is_slug = color.len() <= MAX_ICON_KEY_LENGTH
            && color
                .chars()
                .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-');
        if !is_slug {
            return Err(ApiError::bad_request("That workspace colour is not valid."));
        }
    }
    state
        .storage
        .set_workspace_setting(&workspace_id, COLOR_SETTING, serde_json::json!(color))
        .await
        .map_err(map_storage_error)?;
    record_workspace_activity(
        &state,
        &workspace_id,
        &subject.user_id,
        "workspace_color_updated",
        "workspace",
        Some(&workspace_id),
        if color.is_some() {
            "Changed the workspace colour.".to_owned()
        } else {
            "Reset the workspace colour to the default.".to_owned()
        },
    )
    .await;
    Ok(Json(WorkspaceColorResponse { color }))
}

#[derive(Debug, serde::Deserialize)]
pub(crate) struct ArchiveWorkspaceRequest {
    pub(crate) archived: bool,
}

#[derive(Debug, serde::Serialize)]
pub(crate) struct ArchiveWorkspaceResponse {
    archived_at: Option<String>,
}

/// Archives a workspace (kept whole, read-only) or restores it. The owner only.
pub(crate) async fn set_workspace_archived(
    ManagingSubject(subject): ManagingSubject,
    State(state): State<AppState>,
    Path(workspace_id): Path<String>,
    Json(request): Json<ArchiveWorkspaceRequest>,
) -> Result<Json<ArchiveWorkspaceResponse>, ApiError> {
    require_workspace_owner(&state, &subject, &workspace_id).await?;
    let archived_at = state
        .storage
        .set_workspace_archived(&workspace_id, request.archived)
        .await
        .map_err(map_storage_error)?;
    let (action, summary) = if request.archived {
        ("workspace_archived", "Archived the workspace: it is now read-only.")
    } else {
        ("workspace_restored", "Restored the workspace from the archive.")
    };
    record_workspace_activity(
        &state,
        &workspace_id,
        &subject.user_id,
        action,
        "workspace",
        Some(&workspace_id),
        summary.to_owned(),
    )
    .await;
    Ok(Json(ArchiveWorkspaceResponse { archived_at }))
}

#[derive(Debug, serde::Deserialize)]
pub(crate) struct CleanUpWorkspaceRequest {
    /// The workspace's name, as the person typed it to confirm.
    confirm_name: String,
}

/// Removes everything stored in a workspace and keeps the workspace, its members and its settings. The owner only.
pub(crate) async fn clean_up_workspace(
    ManagingSubject(subject): ManagingSubject,
    State(state): State<AppState>,
    Path(workspace_id): Path<String>,
    Json(request): Json<CleanUpWorkspaceRequest>,
) -> Result<StatusCode, ApiError> {
    require_workspace_owner(&state, &subject, &workspace_id).await?;
    state
        .storage
        .empty_workspace(&workspace_id, &request.confirm_name)
        .await
        .map_err(map_storage_error)?;
    record_workspace_activity(
        &state,
        &workspace_id,
        &subject.user_id,
        "workspace_cleaned_up",
        "workspace",
        Some(&workspace_id),
        "Removed everything stored in the workspace.".to_owned(),
    )
    .await;
    Ok(StatusCode::NO_CONTENT)
}

pub(crate) async fn delete_workspace(
    ManagingSubject(subject): ManagingSubject,
    State(state): State<AppState>,
    Path(workspace_id): Path<String>,
) -> Result<StatusCode, ApiError> {
    require_workspace_owner(&state, &subject, &workspace_id).await?;
    state
        .core
        .delete_workspace(workspace_id.clone())
        .await
        .map_err(map_core_error)?;
    // Maintenance ends it when the server stops before that.
    tokio::spawn(async move {
        if let Err(error) = state.storage.finish_workspace_deletion(&workspace_id).await {
            tracing::warn!(workspace_id, error = %format!("{error:#}"), "A deleted workspace still has content; maintenance tries again");
        }
    });
    Ok(StatusCode::NO_CONTENT)
}

pub(crate) async fn workspace_overview(
    subject: AuthenticatedSubject,
    State(state): State<AppState>,
    Path(workspace_id): Path<String>,
) -> Result<Json<WorkspaceOverview>, ApiError> {
    require_workspace_read(&state, &subject, &workspace_id).await?;
    state
        .core
        .workspace_overview(workspace_id)
        .await
        .map(Json)
        .map_err(map_core_error)
}

pub(crate) async fn workspace_metrics(
    subject: AuthenticatedSubject,
    State(state): State<AppState>,
    Path(workspace_id): Path<String>,
) -> Result<Json<WorkspaceMetricsResponse>, ApiError> {
    require_workspace_read(&state, &subject, &workspace_id).await?;
    consume_heavy_quota(&state, &subject)?;
    let started = std::time::Instant::now();
    let overview = state
        .core
        .workspace_overview(workspace_id.clone())
        .await
        .map_err(map_core_error)?;
    let freshness_threshold = (Utc::now() - ChronoDuration::days(7)).to_rfc3339();
    let stats = state
        .storage
        .workspace_artifact_stats(&workspace_id, &freshness_threshold)
        .await
        .map_err(map_storage_error)?;
    let activity = state
        .storage
        .list_workspace_activity(&workspace_id, 100)
        .await
        .map_err(map_storage_error)?;
    let members = state
        .storage
        .list_workspace_members(&workspace_id)
        .await
        .map_err(map_storage_error)?;
    let collaboration = state
        .storage
        .workspace_collaboration_counts(&workspace_id)
        .await
        .map_err(map_storage_error)?;
    let review_figures = state
        .storage
        .workspace_review_figures(&workspace_id, &(Utc::now() - ChronoDuration::days(90)).to_rfc3339())
        .await
        .map_err(map_storage_error)?;
    let needing_review_files = state
        .storage
        .artifacts_needing_review(&workspace_id)
        .await
        .map_err(map_storage_error)?
        .len() as i64;
    let needing_review_cards = state
        .storage
        .memory_cards_needing_review(&workspace_id)
        .await
        .map_err(map_storage_error)?
        .len() as i64;
    let mut artifact_types = BTreeMap::<String, i64>::new();
    let mut artifact_bytes_by_type = BTreeMap::<String, i64>::new();
    let mut languages = BTreeMap::<String, i64>::new();
    let mut activity_actions = BTreeMap::<String, i64>::new();
    let mut member_roles = BTreeMap::<String, i64>::new();
    let today = Utc::now().date_naive();
    let mut activity_by_day = (0..14)
        .rev()
        .map(|offset| ((today - ChronoDuration::days(offset)).to_string(), 0))
        .collect::<BTreeMap<_, _>>();
    for (artifact_type, files, bytes) in &stats.by_type {
        let label = artifact_type_label(artifact_type).to_owned();
        *artifact_types.entry(label.clone()).or_default() += files;
        *artifact_bytes_by_type.entry(label).or_default() += bytes;
    }
    for (language, files) in &stats.by_language {
        *languages.entry(language.clone()).or_default() += files;
    }
    let indexed_artifact_count = stats.indexed;
    let total_artifact_bytes = stats.total_bytes;
    let indexed_artifact_bytes = stats.indexed_bytes;
    let artifacts_created_last_7_days = stats.created_since;
    let artifacts_updated_last_7_days = stats.updated_since;
    for event in &activity {
        *activity_actions.entry(event.action.replace('_', " ")).or_default() += 1;
        if let Some(day) = event.created_at.get(..10) {
            if let Some(count) = activity_by_day.get_mut(day) {
                *count += 1;
            }
        }
    }
    for member in &members {
        *member_roles
            .entry(workspace_role_label(&member.role).to_owned())
            .or_default() += 1;
    }

    let (evidence, versions, trash) = state
        .storage
        .workspace_bytes_by_use(&workspace_id)
        .await
        .map_err(map_storage_error)?;
    let previews = state.converter.workspace_preview_bytes(&workspace_id) as i64;
    let storage_by_use = [
        ("Evidence", evidence),
        ("Earlier versions", versions),
        ("Previews", previews),
        ("Trash", trash),
    ];
    let storage_by_use = storage_by_use.map(|(label, bytes)| (label.to_owned(), bytes));

    let embedded_chunk_count = state
        .core
        .embedding_coverage(&workspace_id)
        .await
        .map_err(map_core_error)?
        .map(|(embedded, _)| embedded);

    record_timing(
        "metrics",
        &workspace_id,
        started,
        overview.artifact_count.max(0) as usize,
    );
    Ok(Json(WorkspaceMetricsResponse {
        workspace_id,
        generated_at: Utc::now().to_rfc3339(),
        embedded_chunk_count,
        source_count: overview.source_count,
        member_count: members.len() as i64,
        artifact_count: overview.artifact_count,
        indexed_artifact_count,
        pending_artifact_count: overview.artifact_count - indexed_artifact_count,
        total_artifact_bytes,
        indexed_artifact_bytes,
        pending_artifact_bytes: total_artifact_bytes - indexed_artifact_bytes,
        chunk_count: overview.chunk_count,
        symbol_count: overview.symbol_count,
        memory_card_count: overview.memory_card_count,
        open_task_count: collaboration.open_tasks,
        in_progress_task_count: collaboration.in_progress_tasks,
        blocked_task_count: collaboration.blocked_tasks,
        completed_task_count: collaboration.completed_tasks,
        overdue_task_count: collaboration.overdue_tasks,
        comment_count: collaboration.comments,
        recent_activity_count: activity.len() as i64,
        artifacts_created_last_7_days,
        artifacts_updated_last_7_days,
        repository_count: review_figures.repositories,
        repositories_in_sync: review_figures.repositories_in_sync,
        reviewed_last_90_days: review_figures.reviewed_recently,
        needing_review_files,
        needing_review_cards,
        duplicate_file_count: review_figures.duplicate_files,
        activity_actions: metric_breakdown(activity_actions),
        activity_by_day: metric_timeline(activity_by_day),
        member_roles: metric_breakdown(member_roles),
        artifact_types: metric_breakdown(artifact_types),
        artifact_bytes_by_type: metric_breakdown(artifact_bytes_by_type),
        storage_by_use: metric_breakdown(BTreeMap::from(storage_by_use)),
        languages: metric_breakdown(languages),
    }))
}

pub(crate) fn artifact_type_label(artifact_type: &ArtifactType) -> &'static str {
    match artifact_type {
        ArtifactType::File => "File",
        ArtifactType::MarkdownDoc => "Markdown",
        ArtifactType::CodeFile => "Code",
        ArtifactType::Image => "Image",
        ArtifactType::Issue => "Issue",
        ArtifactType::Pr => "Pull request",
        ArtifactType::Decision => "Decision",
        ArtifactType::Incident => "Incident",
        ArtifactType::Runbook => "Runbook",
        ArtifactType::ApiSpec => "API specification",
        ArtifactType::Note => "Note",
        ArtifactType::Repository => "Repository",
    }
}

pub(crate) fn metric_breakdown(values: BTreeMap<String, i64>) -> Vec<WorkspaceMetricBreakdown> {
    let mut values = values
        .into_iter()
        .map(|(label, value)| WorkspaceMetricBreakdown { label, value })
        .collect::<Vec<_>>();
    values.sort_by(|left, right| right.value.cmp(&left.value).then_with(|| left.label.cmp(&right.label)));
    values
}

pub(crate) fn metric_timeline(values: BTreeMap<String, i64>) -> Vec<WorkspaceMetricBreakdown> {
    values
        .into_iter()
        .map(|(label, value)| WorkspaceMetricBreakdown { label, value })
        .collect()
}

pub(crate) async fn workspace_capabilities(
    subject: AuthenticatedSubject,
    State(state): State<AppState>,
    Path(workspace_id): Path<String>,
) -> Result<Json<WorkspaceCapabilities>, ApiError> {
    let role = require_workspace_read(&state, &subject, &workspace_id).await?;
    let may_use_ai = ai_access::role_may_use_ai(&state, &workspace_id, &role).await?;
    let mut capabilities = capabilities_for_role(role, may_use_ai);
    if state
        .storage
        .workspace_is_archived(&workspace_id)
        .await
        .map_err(map_storage_error)?
    {
        capabilities.can_write_content = false;
        capabilities.can_delete_content = false;
        capabilities.can_create_tasks = false;
        capabilities.can_comment = false;
        capabilities.can_use_ai = false;
        capabilities.can_generate_ai_overview = false;
    }
    Ok(Json(capabilities))
}

/// What a file, memory card, task, project or folder is connected to (V0.11.293).
#[derive(Debug, serde::Deserialize)]
pub(crate) struct ConnectionsQuery {
    kind: String,
    id: String,
}

pub(crate) async fn workspace_connections(
    subject: AuthenticatedSubject,
    State(state): State<AppState>,
    Path(workspace_id): Path<String>,
    Query(query): Query<ConnectionsQuery>,
) -> Result<Json<Vec<repomemo_domain::Connection>>, ApiError> {
    require_workspace_read(&state, &subject, &workspace_id).await?;
    if !["file", "card", "task", "project", "folder"].contains(&query.kind.as_str()) {
        return Err(ApiError::bad_request(
            "That is not a kind of thing that has connections.",
        ));
    }
    state
        .core
        .connections(&workspace_id, &query.kind, &query.id, repomemo_api::EdgeReader::Person)
        .await
        .map(Json)
        .map_err(map_core_error)
}

/// The glossary of a workspace, proposed terms included (V0.11.301).
pub(crate) async fn list_glossary(
    subject: AuthenticatedSubject,
    State(state): State<AppState>,
    Path(workspace_id): Path<String>,
    Query(page): Query<ListPage>,
) -> Result<(HeaderMap, Json<Vec<repomemo_domain::GlossaryTerm>>), ApiError> {
    require_workspace_read(&state, &subject, &workspace_id).await?;
    let listed = state
        .storage
        .list_glossary(&workspace_id, false)
        .await
        .map_err(map_storage_error)?;
    page.of(listed, |term| &term.id)
}

/// A person who can edit adds a term; it is approved at once.
pub(crate) async fn create_glossary_term(
    subject: AuthenticatedSubject,
    State(state): State<AppState>,
    Path(workspace_id): Path<String>,
    Json(request): Json<GlossaryTermRequest>,
) -> Result<(StatusCode, Json<repomemo_domain::GlossaryTerm>), ApiError> {
    require_workspace_write(&state, &subject, &workspace_id).await?;
    let term = state
        .storage
        .create_glossary_term(
            &workspace_id,
            &request.term,
            &request.synonyms,
            &request.definition,
            &[],
            true,
            Some(&subject.user_id),
        )
        .await
        .map_err(map_storage_error)?;
    record_workspace_activity(
        &state,
        &workspace_id,
        &subject.user_id,
        "glossary_term_added",
        "glossary",
        Some(&term.id),
        format!("Added the term {}.", term.term),
    )
    .await;
    Ok((StatusCode::CREATED, Json(term)))
}

pub(crate) async fn update_glossary_term(
    subject: AuthenticatedSubject,
    State(state): State<AppState>,
    Path((workspace_id, term_id)): Path<(String, String)>,
    Json(request): Json<GlossaryTermRequest>,
) -> Result<Json<repomemo_domain::GlossaryTerm>, ApiError> {
    require_workspace_write(&state, &subject, &workspace_id).await?;
    state
        .storage
        .update_glossary_term(
            &workspace_id,
            &term_id,
            &request.term,
            &request.synonyms,
            &request.definition,
        )
        .await
        .map(Json)
        .map_err(map_storage_error)
}

pub(crate) async fn approve_glossary_term(
    subject: AuthenticatedSubject,
    State(state): State<AppState>,
    Path((workspace_id, term_id)): Path<(String, String)>,
) -> Result<Json<repomemo_domain::GlossaryTerm>, ApiError> {
    require_workspace_write(&state, &subject, &workspace_id).await?;
    let term = state
        .storage
        .approve_glossary_term(&workspace_id, &term_id, &subject.user_id)
        .await
        .map_err(map_storage_error)?;
    record_workspace_activity(
        &state,
        &workspace_id,
        &subject.user_id,
        "glossary_term_approved",
        "glossary",
        Some(&term.id),
        format!("Approved the term {}.", term.term),
    )
    .await;
    Ok(Json(term))
}

pub(crate) async fn delete_glossary_term(
    subject: AuthenticatedSubject,
    State(state): State<AppState>,
    Path((workspace_id, term_id)): Path<(String, String)>,
) -> Result<StatusCode, ApiError> {
    require_workspace_write(&state, &subject, &workspace_id).await?;
    if state
        .storage
        .delete_glossary_term(&workspace_id, &term_id)
        .await
        .map_err(map_storage_error)?
    {
        Ok(StatusCode::NO_CONTENT)
    } else {
        Err(ApiError::not_found("That term was not found."))
    }
}

/// Proposes terms from the approved brief's vocabulary and from memory cards titled like a name. The answer is the glossary.
pub(crate) async fn suggest_glossary_terms(
    subject: AuthenticatedSubject,
    State(state): State<AppState>,
    Path(workspace_id): Path<String>,
) -> Result<Json<Vec<repomemo_domain::GlossaryTerm>>, ApiError> {
    require_workspace_write(&state, &subject, &workspace_id).await?;
    state
        .core
        .suggest_glossary(&workspace_id)
        .await
        .map_err(map_core_error)?;
    state
        .storage
        .list_glossary(&workspace_id, false)
        .await
        .map(Json)
        .map_err(map_storage_error)
}

/// The decisions of a workspace, each with its status, who decided, what it replaced and what names it (V0.11.297).
pub(crate) async fn workspace_decisions(
    subject: AuthenticatedSubject,
    State(state): State<AppState>,
    Path(workspace_id): Path<String>,
    Query(page): Query<ListPage>,
) -> Result<(HeaderMap, Json<Vec<repomemo_domain::DecisionEntry>>), ApiError> {
    require_workspace_read(&state, &subject, &workspace_id).await?;
    let listed = state
        .core
        .decisions(&workspace_id, repomemo_api::EdgeReader::Person)
        .await
        .map_err(map_core_error)?;
    page.of(listed, |decision| &decision.artifact_id)
}

/// States a typed link between two files or memory cards of the workspace (V0.11.296). The person must be able to change it.
/// `supersedes` marks the replaced file the way its lifecycle form does. Answers with the connections of the link's source.
pub(crate) async fn add_typed_link(
    subject: AuthenticatedSubject,
    State(state): State<AppState>,
    Path(workspace_id): Path<String>,
    Json(request): Json<TypedLinkRequest>,
) -> Result<Json<Vec<repomemo_domain::Connection>>, ApiError> {
    require_workspace_write(&state, &subject, &workspace_id).await?;
    let from = (request.from_kind.as_str(), request.from_id.as_str());
    let to = (request.to_kind.as_str(), request.to_id.as_str());
    if request.relation == "supersedes" {
        if from.0 != "file" || to.0 != "file" {
            return Err(ApiError::bad_request("Only a file can replace a file."));
        }
        for id in [from.1, to.1] {
            let file = state
                .storage
                .get_artifact_summary(id)
                .await
                .map_err(map_storage_error)?;
            if file.workspace_id != workspace_id {
                return Err(ApiError::bad_request("Both files must be in this workspace."));
            }
        }
        state
            .storage
            .supersede_artifact(to.1, from.1, Some(&subject.user_id))
            .await
            .map_err(map_storage_error)?;
    } else {
        state
            .storage
            .add_typed_link(&workspace_id, from, to, &request.relation, &subject.user_id)
            .await
            .map_err(map_storage_error)?;
    }
    record_workspace_activity(
        &state,
        &workspace_id,
        &subject.user_id,
        "typed_link_added",
        request.from_kind.as_str(),
        Some(&request.from_id),
        format!("Linked two things: {}.", request.relation.replace('_', " ")),
    )
    .await;
    state
        .core
        .connections(&workspace_id, from.0, from.1, repomemo_api::EdgeReader::Person)
        .await
        .map(Json)
        .map_err(map_core_error)
}

/// Takes a typed link away. The answer is the source's connections.
pub(crate) async fn remove_typed_link(
    subject: AuthenticatedSubject,
    State(state): State<AppState>,
    Path(workspace_id): Path<String>,
    Query(request): Query<TypedLinkRequest>,
) -> Result<Json<Vec<repomemo_domain::Connection>>, ApiError> {
    require_workspace_write(&state, &subject, &workspace_id).await?;
    let from = (request.from_kind.as_str(), request.from_id.as_str());
    let to = (request.to_kind.as_str(), request.to_id.as_str());
    if request.relation == "supersedes" {
        state
            .storage
            .restore_superseded(to.1, from.1, &subject.user_id)
            .await
            .map_err(map_storage_error)?;
    } else {
        state
            .storage
            .remove_typed_link(&workspace_id, from, to, &request.relation)
            .await
            .map_err(map_storage_error)?;
    }
    state
        .core
        .connections(&workspace_id, from.0, from.1, repomemo_api::EdgeReader::Person)
        .await
        .map(Json)
        .map_err(map_core_error)
}

pub(crate) async fn workspace_knowledge_map(
    subject: AuthenticatedSubject,
    State(state): State<AppState>,
    Path(workspace_id): Path<String>,
) -> Result<Json<KnowledgeMap>, ApiError> {
    require_workspace_read(&state, &subject, &workspace_id).await?;
    consume_heavy_quota(&state, &subject)?;
    let started = std::time::Instant::now();
    let version = state
        .storage
        .workspace_content_version(&workspace_id)
        .await
        .map_err(map_storage_error)?;
    if let Some(map) = state.derived.knowledge_map(&workspace_id, &version) {
        record_timing("knowledge_map_cached", &workspace_id, started, map.nodes.len());
        return Ok(Json(map));
    }
    let map = state.core.knowledge_map(&workspace_id).await.map_err(map_core_error)?;
    state.derived.keep_knowledge_map(&workspace_id, version, map.clone());
    record_timing("knowledge_map", &workspace_id, started, map.nodes.len());
    Ok(Json(map))
}

pub(crate) async fn list_workspace_activity(
    subject: AuthenticatedSubject,
    State(state): State<AppState>,
    Path(workspace_id): Path<String>,
) -> Result<Json<Vec<WorkspaceActivityEvent>>, ApiError> {
    require_workspace_admin(&state, &subject, &workspace_id).await?;
    state
        .storage
        .list_workspace_activity(&workspace_id, 100)
        .await
        .map(Json)
        .map_err(map_storage_error)
}

pub(crate) async fn workspace_activity_calendar(
    subject: AuthenticatedSubject,
    State(state): State<AppState>,
    Path(workspace_id): Path<String>,
) -> Result<Json<WorkspaceActivityCalendarResponse>, ApiError> {
    require_workspace_admin(&state, &subject, &workspace_id).await?;
    let today = Utc::now().date_naive();
    let mut activity_by_day = (0..365)
        .rev()
        .map(|offset| ((today - ChronoDuration::days(offset)).to_string(), 0))
        .collect::<BTreeMap<_, _>>();
    let rows = state
        .storage
        .workspace_activity_by_day(&workspace_id, &(Utc::now() - ChronoDuration::days(364)).to_rfc3339())
        .await
        .map_err(map_storage_error)?;
    for (day, count) in rows {
        if let Some(value) = activity_by_day.get_mut(&day) {
            *value = count;
        }
    }
    let total_activity_count = activity_by_day.values().sum();
    Ok(Json(WorkspaceActivityCalendarResponse {
        total_activity_count,
        activity_by_day: metric_timeline(activity_by_day),
    }))
}

pub(crate) async fn record_workspace_activity(
    state: &AppState,
    workspace_id: &str,
    actor_user_id: &str,
    action: &str,
    subject_type: &str,
    subject_id: Option<&str>,
    summary: String,
) {
    if let Err(error) = state
        .storage
        .record_workspace_activity(
            workspace_id,
            Some(actor_user_id),
            action,
            subject_type,
            subject_id,
            &summary,
        )
        .await
    {
        tracing::error!(error = %error, workspace_id, action, "Failed to record workspace activity");
    }
}

#[derive(Deserialize)]
pub(crate) struct GuestExpiryRequest {
    /// A day such as 2026-12-31 (the end of that day, UTC), a moment (RFC 3339), or null for no end date.
    expires_at: Option<String>,
}

/// The guests of the workspace and when their access ends, for its administrators.
pub(crate) async fn list_guests(
    subject: AuthenticatedSubject,
    State(state): State<AppState>,
    Path(workspace_id): Path<String>,
) -> Result<Json<Value>, ApiError> {
    require_workspace_admin(&state, &subject, &workspace_id).await?;
    let guests = state
        .storage
        .list_workspace_guests(&workspace_id)
        .await
        .map_err(map_storage_error)?;
    Ok(Json(json!({"guests":guests})))
}

fn guest_end(value: &str) -> Result<String, ApiError> {
    let value = value.trim();
    if let Ok(day) = chrono::NaiveDate::parse_from_str(value, "%Y-%m-%d") {
        let end = day.and_hms_opt(23, 59, 59).expect("a valid time").and_utc();
        return Ok(end.to_rfc3339());
    }
    chrono::DateTime::parse_from_rfc3339(value)
        .map(|moment| moment.with_timezone(&Utc).to_rfc3339())
        .map_err(|_| ApiError::bad_request("Enter the end as a day such as 2026-12-31."))
}

/// Gives a guest an end date, renews it, or removes it. At the end the guest can no longer read, search, export or
/// receive events, and their tokens stop reaching the workspace. Administrators cannot change another administrator.
pub(crate) async fn set_guest_expiry(
    ManagingSubject(subject): ManagingSubject,
    State(state): State<AppState>,
    Path((workspace_id, user_id)): Path<(String, String)>,
    Json(request): Json<GuestExpiryRequest>,
) -> Result<Json<Value>, ApiError> {
    let caller = require_workspace_admin(&state, &subject, &workspace_id).await?;
    if matches!(caller, WorkspaceRole::Admin) {
        // An expired membership has no effective role, so the guest list (which keeps expired ones) is read too: an
        // administrator may not renew an outside administrator whose access already ended.
        let active = state
            .storage
            .workspace_role_for_user(&user_id, &workspace_id)
            .await
            .map_err(map_storage_error)?;
        let listed = state
            .storage
            .list_workspace_guests(&workspace_id)
            .await
            .map_err(map_storage_error)?
            .iter()
            .any(|guest| guest["user_id"] == user_id.as_str() && guest["role"] == "admin");
        if matches!(active, Some(WorkspaceRole::Owner | WorkspaceRole::Admin)) || listed {
            return Err(ApiError::forbidden());
        }
    }
    let end = request.expires_at.as_deref().map(guest_end).transpose()?;
    let renewed = state
        .storage
        .set_guest_expiry(&workspace_id, &user_id, end.as_deref())
        .await
        .map_err(map_storage_error)?;
    let (action, summary) = match (&end, renewed) {
        (Some(end), true) => ("guest_access_renewed", format!("Renewed guest access until {end}.")),
        (Some(end), false) => ("guest_expiry_set", format!("Guest access ends {end}.")),
        (None, _) => ("guest_expiry_removed", "Guest access no longer ends.".to_owned()),
    };
    record_workspace_activity(
        &state,
        &workspace_id,
        &subject.user_id,
        action,
        "user",
        Some(&user_id),
        summary.clone(),
    )
    .await;
    crate::system::audit(
        &state,
        &subject,
        action,
        format!("{summary} Workspace {workspace_id}, user {user_id}."),
    )
    .await;
    Ok(Json(json!({"expires_at":end})))
}
