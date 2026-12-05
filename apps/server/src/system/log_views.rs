//! The server's logs, log files and audit events.

use super::*;

#[derive(Debug, Deserialize)]
pub(crate) struct LogsQuery {
    pub(crate) level: Option<String>,
    /// Kept for older clients: the same as `category=security`.
    #[serde(default)]
    pub(crate) audit: bool,
    pub(crate) category: Option<String>,
    pub(crate) workspace: Option<String>,
    pub(crate) q: Option<String>,
    pub(crate) after: Option<u64>,
    pub(crate) limit: Option<usize>,
    /// Read this day's file (`YYYY-MM-DD`) instead of the recent events in
    /// memory.
    pub(crate) day: Option<String>,
}

#[derive(Debug, Serialize)]
pub(crate) struct LogsResponse {
    /// False when the server runs without log capture (only in tests).
    pub(crate) capturing: bool,
    /// `memory` (recent events) or `file` (a day's file).
    pub(crate) source: &'static str,
    pub(crate) records: Vec<LogRecord>,
}

pub(crate) async fn logs(
    subject: AuthenticatedSubject,
    State(state): State<AppState>,
    Query(query): Query<LogsQuery>,
) -> Result<Json<LogsResponse>, ApiError> {
    require_system_admin(&subject)?;
    let filter = LogQuery {
        min_level: query.level,
        category: query.category.or_else(|| query.audit.then(|| "security".to_owned())),
        workspace_id: query.workspace,
        contains: query.q,
        after: query.after,
        limit: query.limit.unwrap_or(300),
    };
    if let Some(day) = query.day.filter(|day| !day.is_empty()) {
        let data_dir = PathBuf::from(&state.instance.data_dir);
        let records = tokio::task::spawn_blocking(move || logs::read_log_file(&data_dir, &day, &filter))
            .await
            .map_err(ApiError::internal)?
            .map_err(|error| ApiError::not_found(format!("{error:#}")))?;
        return Ok(Json(LogsResponse {
            capturing: logs::buffer().is_some(),
            source: "file",
            records: visible_records(&subject, records),
        }));
    }
    let Some(buffer) = logs::buffer() else {
        return Ok(Json(LogsResponse {
            capturing: false,
            source: "memory",
            records: Vec::new(),
        }));
    };
    Ok(Json(LogsResponse {
        capturing: true,
        source: "memory",
        records: visible_records(&subject, buffer.query(&filter)),
    }))
}

#[derive(Debug, Serialize)]
pub(crate) struct LogCategoryView {
    pub(crate) key: &'static str,
    pub(crate) label: &'static str,
    pub(crate) level: String,
}

#[derive(Debug, Serialize)]
pub(crate) struct LogFilesResponse {
    pub(crate) files: Vec<LogFileInfo>,
    pub(crate) writing_files: bool,
    pub(crate) retention_days: i64,
    pub(crate) console_format: &'static str,
    /// The filter in force, in tracing's directive syntax.
    pub(crate) effective_filter: Option<String>,
    /// A `RUST_LOG` filter from the environment is in force instead of the
    /// levels below.
    pub(crate) environment_filter: bool,
    pub(crate) default_level: String,
    pub(crate) categories: Vec<LogCategoryView>,
}

/// Workspace activity names people's evidence and actions; app
/// administrators have no access to workspaces, so they do not see it in the
/// logs either (review M8).
pub(crate) fn visible_records(subject: &AuthenticatedSubject, mut records: Vec<LogRecord>) -> Vec<LogRecord> {
    if !subject.is_system_admin {
        records.retain(|record| record.category != "activity");
    }
    records
}

/// The day files kept, and how logging is set up now.
pub(crate) async fn log_files(
    subject: AuthenticatedSubject,
    State(state): State<AppState>,
) -> Result<Json<LogFilesResponse>, ApiError> {
    require_system_admin(&subject)?;
    let settings = state.settings();
    let data_dir = PathBuf::from(&state.instance.data_dir);
    let files = tokio::task::spawn_blocking(move || logs::list_log_files(&data_dir))
        .await
        .map_err(ApiError::internal)?;
    let logging = &settings.logging;
    Ok(Json(LogFilesResponse {
        files,
        writing_files: logs::writing_files(),
        retention_days: logging.retention_days,
        console_format: logging.console_format.as_str(),
        effective_filter: logs::effective_filter(),
        environment_filter: logging.env_filter.is_some(),
        default_level: logging.level.clone(),
        categories: CATEGORIES
            .iter()
            .filter(|category| subject.is_system_admin || category.key != "activity")
            .map(|category| LogCategoryView {
                key: category.key,
                label: category.label,
                level: logging
                    .categories
                    .get(category.key)
                    .cloned()
                    .unwrap_or_else(|| category.default_level.to_owned()),
            })
            .collect(),
    }))
}

/// A day's log file as a download.
pub(crate) async fn download_log_file(
    subject: AuthenticatedSubject,
    State(state): State<AppState>,
    Path(day): Path<String>,
) -> Result<Response, ApiError> {
    require_full_system_admin(&subject)?;
    let path = logs::log_file_path(&PathBuf::from(&state.instance.data_dir), &day)
        .map_err(|error| ApiError::bad_request(error.to_string()))?;
    let bytes = tokio::fs::read(&path)
        .await
        .map_err(|_| ApiError::not_found(format!("There is no log file for {day}.")))?;
    audit(
        &state,
        &subject,
        "log_file_downloaded",
        format!("Downloaded the log file of {day}."),
    )
    .await;
    let filename = path
        .file_name()
        .and_then(|name| name.to_str())
        .unwrap_or("repomemo.jsonl")
        .to_owned();
    let mut response = Response::new(axum::body::Body::from(bytes));
    let headers = response.headers_mut();
    headers.insert(header::CONTENT_TYPE, HeaderValue::from_static("application/x-ndjson"));
    if let Ok(value) = HeaderValue::from_str(&format!("attachment; filename=\"{filename}\"")) {
        headers.insert(header::CONTENT_DISPOSITION, value);
    }
    Ok(response)
}

#[derive(Debug, Deserialize)]
pub(crate) struct LimitQuery {
    pub(crate) limit: Option<i64>,
}

pub(crate) async fn audit_events(
    subject: AuthenticatedSubject,
    State(state): State<AppState>,
    Query(query): Query<LimitQuery>,
) -> Result<Json<Vec<SystemAuditEvent>>, ApiError> {
    require_system_admin(&subject)?;
    state
        .storage
        .list_system_events(query.limit.unwrap_or(200))
        .await
        .map(Json)
        .map_err(map_storage_error)
}
