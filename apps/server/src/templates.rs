//! Workspace templates over HTTP (roadmap F26a, V0.2.167): the catalogue, a workspace's template and the
//! change of it. A template never reads or changes a right (decision 26): who may do what is settled before and
//! apart from it. Reading is for any member; choosing one needs a workspace owner or administrator with a
//! session or an `admin` token.

use repomemo_domain::{TemplateDetail, TemplateSummary, UpdateWorkspaceTemplateRequest, WorkspaceTemplateView};
use repomemo_templates::{read_folder, Catalogue};

use crate::*;

/// What the operator's folder of templates gave (V0.2.189), kept from the start of the server: shown in System ›
/// Overview and in the server check.
#[derive(Debug, Clone, Default, Serialize)]
pub(crate) struct TemplateFiles {
    /// The folder (`REPOMEMO_TEMPLATES_DIR`), when one is set.
    pub(crate) folder: Option<String>,
    /// Every template this server offers, `general` first, and where each came from (V0.2.190).
    pub(crate) templates: Vec<TemplateListed>,
    /// The templates it added.
    pub(crate) loaded: Vec<TemplateFileLoaded>,
    /// The files it left out, and why.
    pub(crate) problems: Vec<TemplateFileProblem>,
}

/// One template of the catalogue, as System › Overview and the console list it.
#[derive(Debug, Clone, Serialize)]
pub(crate) struct TemplateListed {
    pub(crate) id: String,
    pub(crate) name: String,
    pub(crate) version: u32,
    /// `code` for general, `built-in` for the server's own files, `custom` for the operator's folder.
    pub(crate) source: &'static str,
    /// The file it came from, for a custom template.
    pub(crate) file: Option<String>,
}

fn listed(catalogue: &Catalogue) -> Vec<TemplateListed> {
    catalogue
        .list()
        .iter()
        .map(|template| {
            let custom = catalogue.is_custom(template.id());
            TemplateListed {
                id: template.id().to_owned(),
                name: template.meta.name.clone(),
                version: template.meta.version,
                source: if custom {
                    "custom"
                } else if template.id() == repomemo_templates::GENERAL_ID {
                    "code"
                } else {
                    "built-in"
                },
                file: custom.then(|| format!("{}.json", template.id())),
            }
        })
        .collect()
}

#[derive(Debug, Clone, Serialize)]
pub(crate) struct TemplateFileLoaded {
    pub(crate) id: String,
    pub(crate) name: String,
    pub(crate) file: String,
}

#[derive(Debug, Clone, Serialize)]
pub(crate) struct TemplateFileProblem {
    pub(crate) file: String,
    pub(crate) issues: Vec<TemplateFileIssue>,
}

#[derive(Debug, Clone, Serialize)]
pub(crate) struct TemplateFileIssue {
    /// Where in the template the problem is (`sections.order[1]`); empty for the file as a whole.
    pub(crate) path: String,
    pub(crate) message: String,
    /// Where the JSON reader found it, when it did.
    pub(crate) line: Option<usize>,
    pub(crate) column: Option<usize>,
}

/// What the folder gave when it was last read (V0.12.188).
pub(crate) type HeldTemplateFiles = Arc<std::sync::RwLock<Arc<TemplateFiles>>>;

/// How often the folder is looked at.
const LOOK: std::time::Duration = std::time::Duration::from_secs(15);

/// The JSON files of the folder with their size and time: when this changes, so may a template have.
fn seen(folder: &std::path::Path) -> Vec<(std::ffi::OsString, u64, Option<std::time::SystemTime>)> {
    let mut files: Vec<_> = std::fs::read_dir(folder)
        .into_iter()
        .flatten()
        .flatten()
        .filter(|entry| entry.path().extension().is_some_and(|extension| extension == "json"))
        .filter_map(|entry| {
            let metadata = entry.metadata().ok()?;
            Some((entry.file_name(), metadata.len(), metadata.modified().ok()))
        })
        .collect();
    files.sort();
    files
}

/// Reads the folder again and offers what it gives now; how many templates it adds and how many files were left out.
pub(crate) async fn reload(state: &AppState, folder: std::path::PathBuf) -> anyhow::Result<(usize, usize)> {
    let (catalogue, files) = tokio::task::spawn_blocking(move || load_catalogue(Some(&folder))).await?;
    let counts = (files.loaded.len(), files.problems.len());
    for problem in state.core.replace_template_catalogue(catalogue).await? {
        tracing::warn!(source = %problem.source, "An organization template was left out of the catalogue");
    }
    *state
        .template_files
        .write()
        .unwrap_or_else(std::sync::PoisonError::into_inner) = Arc::new(files);
    Ok(counts)
}

/// Reads the folder again whenever a file of it changed.
pub(crate) fn watch(state: AppState, folder: Option<std::path::PathBuf>) -> tokio::task::JoinHandle<()> {
    tokio::spawn(async move {
        let Some(folder) = folder else { return };
        let mut known = seen(&folder);
        loop {
            tokio::time::sleep(LOOK).await;
            let now = seen(&folder);
            if now != known {
                match reload(&state, folder.clone()).await {
                    Ok(_) => known = now,
                    Err(error) => {
                        tracing::warn!(error = %format!("{error:#}"), "The changed template files could not be read; trying again")
                    }
                }
            }
        }
    })
}

/// The templates this server offers: its own, and the valid files of the operator's folder. A file that is not valid
/// is left out and named; nothing here can stop the server.
pub(crate) fn load_catalogue(folder: Option<&std::path::Path>) -> (Catalogue, TemplateFiles) {
    let builtin = Catalogue::builtin();
    let Some(folder) = folder else {
        return (
            builtin.clone(),
            TemplateFiles {
                templates: listed(builtin),
                ..TemplateFiles::default()
            },
        );
    };
    let read = read_folder(folder);
    let (catalogue, refused) = builtin.extended(read.sources.iter().map(|(name, text)| (name.as_str(), text.as_str())));
    let loaded: Vec<TemplateFileLoaded> = catalogue
        .list()
        .iter()
        .filter(|template| catalogue.is_custom(template.id()))
        .map(|template| TemplateFileLoaded {
            id: template.id().to_owned(),
            name: template.meta.name.clone(),
            file: format!("{}.json", template.id()),
        })
        .collect();
    let problems: Vec<TemplateFileProblem> = read
        .problems
        .into_iter()
        .chain(refused)
        .map(|problem| TemplateFileProblem {
            file: problem.source,
            issues: problem
                .issues
                .into_iter()
                .map(|issue| TemplateFileIssue {
                    path: issue.path.clone(),
                    message: issue.message.clone(),
                    line: issue.line,
                    column: issue.column,
                })
                .collect(),
        })
        .collect();
    tracing::info!(folder = %folder.display(), added = loaded.len(), left_out = problems.len(), "Template files read");
    for problem in &problems {
        for issue in &problem.issues {
            let place = if issue.path.is_empty() {
                String::new()
            } else {
                format!(" ({})", issue.path)
            };
            tracing::warn!(file = %problem.file, "A template file was left out: {}{place}", issue.message);
        }
    }
    let templates = listed(&catalogue);
    (
        catalogue,
        TemplateFiles {
            folder: Some(folder.display().to_string()),
            templates,
            loaded,
            problems,
        },
    )
}

/// The organizations a person belongs to, for the templates that are an organization's own (V0.6.23).
async fn member_organizations(
    state: &AppState,
    subject: &AuthenticatedSubject,
) -> Result<std::collections::HashSet<String>, ApiError> {
    Ok(state
        .storage
        .list_organizations_for_user(&subject.user_id)
        .await
        .map_err(map_storage_error)?
        .into_iter()
        .map(|organization| organization.id)
        .collect())
}

/// The templates this server offers, `general` first: the built-in and operator templates, and the ones saved by an
/// organization the person belongs to. Another organization's templates are not listed.
pub(crate) async fn list_templates(
    subject: AuthenticatedSubject,
    State(state): State<AppState>,
) -> Result<Json<Vec<TemplateSummary>>, ApiError> {
    let organizations = member_organizations(&state, &subject).await?;
    Ok(Json(state.core.template_summaries_for(&organizations)))
}

/// A template of the catalogue as a person looks at it before choosing it (V0.2.177): what it arranges and names.
pub(crate) async fn template_detail(
    subject: AuthenticatedSubject,
    State(state): State<AppState>,
    Path(template_id): Path<String>,
) -> Result<Json<TemplateDetail>, ApiError> {
    // Another organization's template is as good as absent.
    let organizations = member_organizations(&state, &subject).await?;
    if !state
        .core
        .template_summaries_for(&organizations)
        .iter()
        .any(|listed| listed.id == template_id)
    {
        return Err(ApiError::not_found("That template was not found."));
    }
    state
        .core
        .template_detail(&template_id)
        .map(Json)
        .ok_or_else(|| ApiError::not_found("That template was not found."))
}

/// The template the workspace uses and where it came from.
pub(crate) async fn workspace_template(
    subject: AuthenticatedSubject,
    State(state): State<AppState>,
    Path(workspace_id): Path<String>,
) -> Result<Json<WorkspaceTemplateView>, ApiError> {
    require_workspace_read(&state, &subject, &workspace_id).await?;
    let effective = state
        .core
        .effective_template(&workspace_id)
        .await
        .map_err(map_core_error)?;
    Ok(Json(effective.view()))
}

/// The id and the name a workspace's setup is exported under.
#[derive(Debug, Deserialize)]
pub(crate) struct TemplateFileQuery {
    id: String,
    name: String,
}

/// The workspace's setup as a template file to download (V0.2.191), for an owner or administrator. It is the template
/// in force with the adjustments saved on it, under the id and name asked for, and nothing of the workspace.
pub(crate) async fn export_workspace_template(
    subject: AuthenticatedSubject,
    State(state): State<AppState>,
    Path(workspace_id): Path<String>,
    Query(query): Query<TemplateFileQuery>,
) -> Result<Response, ApiError> {
    require_workspace_admin(&state, &subject, &workspace_id).await?;
    let text = state
        .core
        .export_workspace_template(&workspace_id, &query.id, &query.name)
        .await
        .map_err(map_core_error)?;
    let mut headers = HeaderMap::new();
    headers.insert(header::CONTENT_TYPE, HeaderValue::from_static("application/json"));
    // The id passed the checks of a template id, so it is safe in a file name.
    if let Ok(value) = HeaderValue::from_str(&format!("attachment; filename=\"{}.json\"", query.id.trim())) {
        headers.insert(header::CONTENT_DISPOSITION, value);
    }
    headers.insert(header::CACHE_CONTROL, HeaderValue::from_static("no-store"));
    Ok((StatusCode::OK, headers, text).into_response())
}

/// Chooses the workspace's template, or returns it to the default. A change is in the activity feed.
pub(crate) async fn update_workspace_template(
    ManagingSubject(subject): ManagingSubject,
    State(state): State<AppState>,
    Path(workspace_id): Path<String>,
    Json(request): Json<UpdateWorkspaceTemplateRequest>,
) -> Result<Json<WorkspaceTemplateView>, ApiError> {
    require_workspace_admin(&state, &subject, &workspace_id).await?;
    if let Some(id) = request.template_id.as_deref() {
        // An organization's own template can be adopted only by a workspace of that organization.
        let organization = state
            .storage
            .workspace_organization(&workspace_id)
            .await
            .map_err(map_storage_error)?;
        if !state.core.template_allowed(id, organization.as_deref()) {
            return Err(ApiError::not_found("That template was not found."));
        }
    }
    let change = state
        .core
        .set_workspace_template(
            &workspace_id,
            request.template_id.as_deref(),
            request.overrides.as_ref(),
        )
        .await
        .map_err(map_core_error)?;
    if change.changed || change.adjusted {
        let cleared = change
            .effective
            .reference
            .as_ref()
            .is_some_and(|reference| reference.overrides.is_null());
        let summary = match (&request.template_id, change.changed) {
            (None, _) => "Returned the workspace template to the default.".to_owned(),
            (Some(_), true) => format!(
                "Changed the workspace template to {}.",
                change.effective.template.meta.name
            ),
            (Some(_), false) if cleared => "Reset the workspace template's adjustments.".to_owned(),
            (Some(_), false) => "Adjusted the workspace template.".to_owned(),
        };
        record_workspace_activity(
            &state,
            &workspace_id,
            &subject.user_id,
            "workspace_template_changed",
            "workspace",
            Some(&workspace_id),
            summary,
        )
        .await;
    }
    Ok(Json(change.effective.view()))
}
