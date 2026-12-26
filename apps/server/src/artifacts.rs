use crate::*;
use axum::body::Body;
use repomemo_storage::StagedBlob;

pub(crate) async fn list_artifact_index_failures(
    subject: AuthenticatedSubject,
    State(state): State<AppState>,
    Path(workspace_id): Path<String>,
) -> Result<Json<Vec<ArtifactIndexFailure>>, ApiError> {
    require_workspace_read(&state, &subject, &workspace_id).await?;
    state
        .storage
        .list_index_failures(&workspace_id)
        .await
        .map(Json)
        .map_err(map_storage_error)
}

/// The most files a call to the file list returns when it does not ask for a page.
const UNPAGED_ARTIFACT_CAP: i64 = 2_000;
/// What one query may ask for in kinds of file: a view names a dozen, no more.
const MAX_KIND_FILTERS: usize = 16;
const MAX_KIND_EXTENSIONS: usize = 32;

pub(crate) async fn list_artifacts(
    subject: AuthenticatedSubject,
    State(state): State<AppState>,
    Path(workspace_id): Path<String>,
    Query(page): Query<PageQuery>,
) -> Result<(HeaderMap, Json<Vec<SharedArtifactSummary>>), ApiError> {
    require_workspace_read(&state, &subject, &workspace_id).await?;
    // The page is cut in SQL, and only its files' folders and repositories are looked up. A call
    // without `limit` gets the first `UNPAGED_ARTIFACT_CAP` files and a header that says so.
    let (limit, capped) = match page.limit {
        Some(limit) => (limit.clamp(1, MAX_PAGE_SIZE) as i64, false),
        None => (UNPAGED_ARTIFACT_CAP, true),
    };
    let (artifacts, total, next_cursor) = if let Some(cursor) = page.cursor.as_deref() {
        let mut artifacts = state
            .storage
            .list_artifacts_after(&workspace_id, cursor, limit + 1)
            .await
            .map_err(map_storage_error)?;
        let more = artifacts.len() as i64 > limit;
        artifacts.truncate(limit as usize);
        let next = more.then(|| artifacts.last().map(|item| item.id.clone())).flatten();
        let (_, total) = state
            .storage
            .list_artifacts_page(&workspace_id, 0, 0)
            .await
            .map_err(map_storage_error)?;
        (artifacts, total, next)
    } else {
        let (mut artifacts, total) = state
            .storage
            .list_artifacts_page(&workspace_id, limit + 1, page.offset.unwrap_or(0) as i64)
            .await
            .map_err(map_storage_error)?;
        let more = artifacts.len() as i64 > limit;
        artifacts.truncate(limit as usize);
        let next = more.then(|| artifacts.last().map(|item| item.id.clone())).flatten();
        (artifacts, total, next)
    };
    let ids: Vec<String> = artifacts.iter().map(|summary| summary.id.clone()).collect();
    let folder_ids = state
        .storage
        .artifact_folder_ids_for(&ids)
        .await
        .map_err(map_storage_error)?;
    let repository_ids = state
        .storage
        .repo_artifact_sources_for(&ids)
        .await
        .map_err(map_storage_error)?;
    let mut headers = HeaderMap::new();
    headers.insert(
        HeaderName::from_static("x-total-count"),
        HeaderValue::from(total.max(0) as u64),
    );
    if let Some(cursor) = next_cursor {
        headers.insert(
            HeaderName::from_static("x-next-cursor"),
            HeaderValue::try_from(cursor).map_err(|_| ApiError::bad_request("Invalid cursor"))?,
        );
    }
    if capped && total > limit {
        headers.insert(
            HeaderName::from_static("x-repomemo-truncated"),
            HeaderValue::from_static("true"),
        );
    }
    Ok((
        headers,
        Json(
            artifacts
                .into_iter()
                .map(|summary| SharedArtifactSummary {
                    folder_id: folder_ids.get(&summary.id).cloned(),
                    repository_id: repository_ids.get(&summary.id).cloned(),
                    summary,
                })
                .collect(),
        ),
    ))
}

pub(crate) async fn list_folders(
    subject: AuthenticatedSubject,
    State(state): State<AppState>,
    Path(workspace_id): Path<String>,
    Query(page): Query<ListPage>,
) -> Result<(HeaderMap, Json<Vec<Folder>>), ApiError> {
    require_workspace_read(&state, &subject, &workspace_id).await?;
    let mut folders = state
        .storage
        .list_folders(&workspace_id)
        .await
        .map_err(map_storage_error)?;
    // A folder closed to CAIRN, or inside one, shows a lock in the file browser (V0.9.93).
    let closed = state
        .storage
        .closed_folder_ids(&workspace_id)
        .await
        .map_err(map_storage_error)?;
    for folder in &mut folders {
        folder.closed_to_cairn = closed.contains(&folder.id);
    }
    page.of(folders, |folder| &folder.id)
}

pub(crate) async fn create_folder(
    subject: AuthenticatedSubject,
    State(state): State<AppState>,
    Path(workspace_id): Path<String>,
    Json(request): Json<CreateFolderRequest>,
) -> Result<(StatusCode, Json<Folder>), ApiError> {
    require_workspace_write(&state, &subject, &workspace_id).await?;
    let folder = state
        .storage
        .create_folder(
            &workspace_id,
            request.parent_id.as_deref().filter(|id| !id.is_empty()),
            &request.name,
            Some(&subject.user_id),
        )
        .await
        .map_err(map_storage_error)?;
    record_workspace_activity(
        &state,
        &workspace_id,
        &subject.user_id,
        "folder_created",
        "folder",
        Some(&folder.id),
        format!("Created folder: {}.", folder.name),
    )
    .await;
    Ok((StatusCode::CREATED, Json(folder)))
}

/// The stored original as a download. Always an attachment, sandboxed and
/// never sniffed, so an uploaded HTML or SVG file cannot run in the browser.
/// The stored bytes of an artifact as a download. The content type comes
/// from the file name (`served_mime_type`), never from what an uploader or a
/// repository claimed, unless `content_type` names one (a rendered PDF).
pub(crate) fn file_response(summary: &ArtifactSummary, bytes: Vec<u8>, content_type: Option<&'static str>) -> Response {
    let filename = summary.path.rsplit(['/', '\\']).next().unwrap_or("download").to_owned();
    let ascii: String = filename
        .chars()
        .map(|character| {
            if character.is_ascii_graphic() && !matches!(character, '"' | '\\' | '%') {
                character
            } else if character == ' ' {
                ' '
            } else {
                '_'
            }
        })
        .collect();
    let encoded: String = filename
        .bytes()
        .map(|byte| {
            if byte.is_ascii_alphanumeric() || b"-_.".contains(&byte) {
                (byte as char).to_string()
            } else {
                format!("%{byte:02X}")
            }
        })
        .collect();
    let mut headers = HeaderMap::new();
    let content_type = content_type.unwrap_or_else(|| served_mime_type(std::path::Path::new(&summary.path)));
    headers.insert(header::CONTENT_TYPE, HeaderValue::from_static(content_type));
    if let Ok(value) = HeaderValue::from_str(&format!("attachment; filename=\"{ascii}\"; filename*=UTF-8''{encoded}")) {
        headers.insert(header::CONTENT_DISPOSITION, value);
    }
    headers.insert(
        HeaderName::from_static("x-content-type-options"),
        HeaderValue::from_static("nosniff"),
    );
    headers.insert(header::CONTENT_SECURITY_POLICY, HeaderValue::from_static("sandbox"));
    (StatusCode::OK, headers, bytes).into_response()
}

pub(crate) async fn download_artifact_file(
    subject: AuthenticatedSubject,
    State(state): State<AppState>,
    Path(artifact_id): Path<String>,
) -> Result<Response, ApiError> {
    let summary = state
        .storage
        .get_artifact_summary(&artifact_id)
        .await
        .map_err(|_| ApiError::bad_request("Artifact was not found."))?;
    require_workspace_read(&state, &subject, &summary.workspace_id).await?;
    let bytes = state
        .storage
        .read_artifact_blob(&artifact_id)
        .await
        .map_err(map_storage_error)?;
    Ok(file_response(&summary, bytes, None))
}

pub(crate) async fn artifact_document_preview(
    subject: AuthenticatedSubject,
    State(state): State<AppState>,
    Path(artifact_id): Path<String>,
) -> Result<Json<DocumentPreview>, ApiError> {
    let summary = state
        .storage
        .get_artifact_summary(&artifact_id)
        .await
        .map_err(|_| ApiError::bad_request("Artifact was not found."))?;
    require_workspace_read(&state, &subject, &summary.workspace_id).await?;
    // A preview starts a document reader, so it counts with the other heavy requests (V0.11.124).
    crate::consume_heavy_quota(&state, &subject)?;
    state
        .core
        .document_preview(&artifact_id)
        .await
        .map(Json)
        .map_err(map_core_error)
}

pub(crate) async fn rendered_preview_status(
    subject: AuthenticatedSubject,
    State(state): State<AppState>,
    Path(artifact_id): Path<String>,
) -> Result<Json<RenderStatusResponse>, ApiError> {
    let summary = state
        .storage
        .get_artifact_summary(&artifact_id)
        .await
        .map_err(|_| ApiError::bad_request("Artifact was not found."))?;
    require_workspace_read(&state, &subject, &summary.workspace_id).await?;
    let (name, message) = match state.converter.state(&state.storage, &summary) {
        RenderState::Ready => ("ready", None),
        RenderState::Converting => ("converting", None),
        RenderState::Disabled => ("disabled", None),
        RenderState::Unsupported => ("unsupported", None),
        RenderState::Failed(message) => ("failed", Some(message)),
    };
    Ok(Json(RenderStatusResponse { state: name, message }))
}

/// The layout-accurate PDF of an Office file, once its conversion is done.
pub(crate) async fn rendered_preview_pdf(
    subject: AuthenticatedSubject,
    State(state): State<AppState>,
    Path(artifact_id): Path<String>,
) -> Result<Response, ApiError> {
    let summary = state
        .storage
        .get_artifact_summary(&artifact_id)
        .await
        .map_err(|_| ApiError::bad_request("Artifact was not found."))?;
    require_workspace_read(&state, &subject, &summary.workspace_id).await?;
    let path = state
        .converter
        .cached_pdf(&summary.workspace_id, &summary.content_hash)
        .ok_or_else(|| ApiError::bad_request("The rendered preview is not ready yet."))?;
    let bytes = tokio::fs::read(path).await.map_err(ApiError::internal)?;
    let mut rendered = summary;
    rendered.mime_type = Some("application/pdf".to_owned());
    rendered.path = format!("{}.pdf", rendered.title);
    Ok(file_response(&rendered, bytes, Some("application/pdf")))
}

/// A short-lived, single-file link that a desktop app (Word, Excel, ...) can
/// fetch without the user's session. It grants read access to one artifact for
/// a few minutes and nothing else.
pub(crate) async fn create_file_link(
    mut subject: AuthenticatedSubject,
    State(state): State<AppState>,
    Path(artifact_id): Path<String>,
) -> Result<Json<FileLinkResponse>, ApiError> {
    // Opening a file changes nothing, so an archived workspace still allows it.
    subject.writes = false;
    let summary = state
        .storage
        .get_artifact_summary(&artifact_id)
        .await
        .map_err(|_| ApiError::bad_request("Artifact was not found."))?;
    require_workspace_read(&state, &subject, &summary.workspace_id).await?;
    let claims = FileLinkClaims {
        sub: artifact_id,
        iss: FILE_LINK_ISSUER.to_owned(),
        exp: jsonwebtoken::get_current_timestamp() + FILE_LINK_TTL_SECONDS,
        jti: random_secret(),
        uid: subject.user_id.clone(),
    };
    let token = encode(
        &Header::new(Algorithm::HS256),
        &claims,
        &EncodingKey::from_secret(state.jwt_secret.as_bytes()),
    )
    .map_err(ApiError::internal)?;
    let filename = summary.path.rsplit(['/', '\\']).next().unwrap_or("download").to_owned();
    Ok(Json(FileLinkResponse {
        token,
        filename,
        expires_in_seconds: FILE_LINK_TTL_SECONDS,
    }))
}

pub(crate) async fn shared_file_by_link(
    State(state): State<AppState>,
    ClientIp(client): ClientIp,
    method: Method,
    Path((token, _filename)): Path<(String, String)>,
) -> Result<Response, ApiError> {
    let mut validation = Validation::new(Algorithm::HS256);
    validation.set_issuer(&[FILE_LINK_ISSUER]);
    let claims = decode::<FileLinkClaims>(
        &token,
        &DecodingKey::from_secret(state.jwt_secret.as_bytes()),
        &validation,
    )
    .map_err(|_| ApiError::unauthorized())?
    .claims;
    // One client, one minute: a link found in a log is no use (review L1).
    let may_fetch = !claims.jti.is_empty()
        && state.guards.file_links.claim(
            &claims.jti,
            &client,
            method != Method::HEAD,
            Duration::from_secs(FILE_LINK_GRACE_SECONDS),
            Duration::from_secs(FILE_LINK_TTL_SECONDS + 5),
        );
    if !may_fetch {
        return Err(ApiError::unauthorized());
    }
    // A link made for someone whose account has since been deactivated.
    let access = state
        .storage
        .user_access(&claims.uid)
        .await
        .map_err(ApiError::internal)?
        .ok_or_else(ApiError::unauthorized)?;
    let summary = state
        .storage
        .get_artifact_summary(&claims.sub)
        .await
        .map_err(|_| ApiError::unauthorized())?;
    // And one made for someone who has since lost the workspace (V0.11.243): asked now, not when the link was made.
    if effective_workspace_role(&state, &claims.uid, access.is_system_admin, &summary.workspace_id)
        .await?
        .is_none()
    {
        return Err(ApiError::unauthorized());
    }
    let bytes = state
        .storage
        .read_artifact_blob(&claims.sub)
        .await
        .map_err(map_storage_error)?;
    Ok(file_response(&summary, bytes, None))
}

pub(crate) async fn rename_folder(
    subject: AuthenticatedSubject,
    State(state): State<AppState>,
    Path((workspace_id, folder_id)): Path<(String, String)>,
    Json(request): Json<RenameFolderRequest>,
) -> Result<Json<Folder>, ApiError> {
    require_workspace_write(&state, &subject, &workspace_id).await?;
    validate_folder(&state, &workspace_id, Some(&folder_id)).await?;
    let folder = state
        .storage
        .rename_folder(&folder_id, &request.name)
        .await
        .map_err(map_storage_error)?;
    record_workspace_activity(
        &state,
        &workspace_id,
        &subject.user_id,
        "folder_renamed",
        "folder",
        Some(&folder.id),
        format!("Renamed folder to {}.", folder.name),
    )
    .await;
    Ok(Json(folder))
}

/// Deletes a folder together with every folder and file inside it.
pub(crate) async fn delete_folder(
    subject: AuthenticatedSubject,
    State(state): State<AppState>,
    Path((workspace_id, folder_id)): Path<(String, String)>,
) -> Result<StatusCode, ApiError> {
    require_workspace_write(&state, &subject, &workspace_id).await?;
    let folder_id = validate_folder(&state, &workspace_id, Some(&folder_id))
        .await?
        .ok_or_else(|| ApiError::bad_request("Folder was not found."))?;
    let folder = state.storage.get_folder(&folder_id).await.map_err(map_storage_error)?;
    let (folder_ids, artifact_ids) = state
        .storage
        .folder_subtree(&folder_id)
        .await
        .map_err(map_storage_error)?;
    for artifact_id in &artifact_ids {
        state
            .core
            .delete_artifact_by(artifact_id.clone(), &subject.user_id)
            .await
            .map_err(map_core_error)?;
    }
    state
        .storage
        .delete_folders(&folder_ids)
        .await
        .map_err(map_storage_error)?;
    record_workspace_activity(
        &state,
        &workspace_id,
        &subject.user_id,
        "folder_deleted",
        "folder",
        Some(&folder_id),
        format!(
            "Deleted folder {} with {} file(s) and {} subfolder(s).",
            folder.name,
            artifact_ids.len(),
            folder_ids.len() - 1
        ),
    )
    .await;
    Ok(StatusCode::NO_CONTENT)
}

pub(crate) async fn move_artifact(
    subject: AuthenticatedSubject,
    State(state): State<AppState>,
    Path(artifact_id): Path<String>,
    Json(request): Json<MoveArtifactRequest>,
) -> Result<Json<SharedArtifactSummary>, ApiError> {
    let current = writable_artifact_summary(&state, &subject, &artifact_id).await?;
    let workspace_id = current.workspace_id.clone();
    let folder_id = validate_folder(&state, &workspace_id, request.folder_id.as_deref()).await?;
    state
        .storage
        .move_artifact_to_folder(&artifact_id, folder_id.as_deref())
        .await
        .map_err(map_storage_error)?;
    record_workspace_activity(
        &state,
        &workspace_id,
        &subject.user_id,
        "evidence_moved",
        "artifact",
        Some(&artifact_id),
        format!("Moved evidence: {}.", current.title),
    )
    .await;
    Ok(Json(SharedArtifactSummary {
        summary: current,
        folder_id,
        repository_id: None,
    }))
}

/// Checks that a folder belongs to the workspace before anything is stored in it.
pub(crate) async fn validate_folder(
    state: &AppState,
    workspace_id: &str,
    folder_id: Option<&str>,
) -> Result<Option<String>, ApiError> {
    let Some(folder_id) = folder_id.filter(|id| !id.is_empty()) else {
        return Ok(None);
    };
    let folder = state
        .storage
        .get_folder(folder_id)
        .await
        .map_err(|_| ApiError::bad_request("Folder was not found."))?;
    if folder.workspace_id != workspace_id {
        return Err(ApiError::bad_request("Folder was not found."));
    }
    Ok(Some(folder.id))
}

pub(crate) async fn query_artifacts(
    ReadingSubject(subject): ReadingSubject,
    State(state): State<AppState>,
    Path(workspace_id): Path<String>,
    Query(page): Query<PageQuery>,
    Json(request): Json<QueryArtifactsRequest>,
) -> Result<(HeaderMap, Json<Vec<SharedArtifactSummary>>), ApiError> {
    require_workspace_read(&state, &subject, &workspace_id).await?;
    consume_heavy_quota(&state, &subject)?;
    let started = std::time::Instant::now();
    // A call without `limit` gets the first `UNPAGED_ARTIFACT_CAP` matches, as the file list does.
    let limit = page
        .limit
        .map_or(UNPAGED_ARTIFACT_CAP, |limit| limit.clamp(1, MAX_PAGE_SIZE) as i64);
    let (artifacts, total) = state
        .storage
        .query_artifacts(&ArtifactQuery {
            workspace_id: workspace_id.clone(),
            text: request.query.trim().to_owned(),
            artifact_types: request.artifact_types,
            languages: request.languages,
            source_ids: request.source_ids,
            indexed: request.indexed,
            in_folder: request.folder_id.filter(|id| !id.is_empty()),
            top_level_only: request.top_level,
            ledger_only: request.ledger_only,
            label_id: request.label_id.filter(|id| !id.is_empty()),
            kinds: request
                .kinds
                .into_iter()
                .take(MAX_KIND_FILTERS)
                .map(|kind| KindFilter {
                    artifact_types: kind.artifact_types,
                    not_artifact_types: kind.not_artifact_types,
                    extensions: kind.extensions.into_iter().take(MAX_KIND_EXTENSIONS).collect(),
                    not_extensions: kind.not_extensions.into_iter().take(MAX_KIND_EXTENSIONS).collect(),
                })
                .collect(),
            limit: Some(limit + 1),
            offset: if page.cursor.is_some() {
                0
            } else {
                page.offset.unwrap_or(0) as i64
            },
            after_id: page.cursor.clone(),
            sort: request.sort.as_deref().and_then(repomemo_storage::ArtifactSort::parse),
            descending: request.descending,
            ..Default::default()
        })
        .await
        .map_err(map_storage_error)?;
    let mut artifacts = artifacts;
    let more = artifacts.len() as i64 > limit;
    artifacts.truncate(limit as usize);
    record_timing("artifact_query", &workspace_id, started, artifacts.len());
    let mut headers = HeaderMap::new();
    headers.insert(
        HeaderName::from_static("x-total-count"),
        HeaderValue::from(total.max(0) as u64),
    );
    if more {
        if let Some(last) = artifacts.last() {
            headers.insert(
                HeaderName::from_static("x-next-cursor"),
                HeaderValue::try_from(&last.id).map_err(|_| ApiError::bad_request("Invalid cursor"))?,
            );
        }
    }
    if page.limit.is_none() && total > limit {
        headers.insert(
            HeaderName::from_static("x-repomemo-truncated"),
            HeaderValue::from_static("true"),
        );
    }
    let ids: Vec<String> = artifacts.iter().map(|summary| summary.id.clone()).collect();
    let folder_ids = state
        .storage
        .artifact_folder_ids_for(&ids)
        .await
        .map_err(map_storage_error)?;
    let repository_ids = state
        .storage
        .repo_artifact_sources_for(&ids)
        .await
        .map_err(map_storage_error)?;
    let artifacts = artifacts
        .into_iter()
        .map(|summary| SharedArtifactSummary {
            folder_id: folder_ids.get(&summary.id).cloned(),
            repository_id: repository_ids.get(&summary.id).cloned(),
            summary,
        })
        .collect();
    Ok((headers, Json(artifacts)))
}

pub(crate) async fn create_text_artifact(
    subject: AuthenticatedSubject,
    State(state): State<AppState>,
    Path(workspace_id): Path<String>,
    Json(request): Json<CreateTextArtifactRequest>,
) -> Result<(StatusCode, Json<SharedArtifactSummary>), ApiError> {
    require_workspace_write(&state, &subject, &workspace_id).await?;
    let folder_id = validate_folder(&state, &workspace_id, request.folder_id.as_deref()).await?;
    quotas::check_incoming(&state, &subject, &workspace_id, request.content.len() as u64, false).await?;
    let artifact = state
        .core
        .import_text(workspace_id.clone(), request.title, request.content, request.language)
        .await
        .map_err(map_core_error)?;
    if folder_id.is_some() {
        state
            .storage
            .set_artifact_folder(&artifact.id, folder_id.as_deref())
            .await
            .map_err(map_storage_error)?;
    }
    record_workspace_activity(
        &state,
        &workspace_id,
        &subject.user_id,
        "evidence_stored",
        "artifact",
        Some(&artifact.id),
        format!("Stored evidence: {}.", artifact.title),
    )
    .await;
    state.index_queue.enqueue(&artifact, Some(&subject.user_id));
    Ok((
        StatusCode::CREATED,
        Json(SharedArtifactSummary {
            summary: artifact,
            folder_id,
            repository_id: None,
        }),
    ))
}

/// A file received into a temporary file, with the room it holds in the upload
/// gate until it has been stored (or refused).
struct ReceivedUpload {
    staged: StagedBlob,
    _room: tokio::sync::OwnedSemaphorePermit,
}

/// How large a file of this name may be, and what to say of a larger one.
pub(crate) struct UploadLimit {
    pub(crate) bytes: u64,
    files: &'static str,
    /// An administrator set it for this kind; else it is the server's own.
    of_kind: bool,
}

impl UploadLimit {
    pub(crate) fn of(state: &AppState, filename: &str) -> Self {
        let settings = state.settings();
        let (files, megabytes) = match repomemo_api::upload_kind(std::path::Path::new(filename)) {
            repomemo_api::UploadKind::Image => ("Images", settings.upload_image_mb),
            repomemo_api::UploadKind::Document => ("Documents", settings.upload_document_mb),
            repomemo_api::UploadKind::Text => ("Text files", settings.upload_text_mb),
        };
        let chosen = megabytes * 1024 * 1024;
        let of_kind = chosen > 0 && chosen < state.max_upload_bytes;
        Self {
            bytes: if of_kind { chosen } else { state.max_upload_bytes },
            files,
            of_kind,
        }
    }

    pub(crate) fn refusal(&self) -> ApiError {
        let limit = quotas::format_bytes(self.bytes);
        let message = if self.of_kind {
            format!(
                "{} may be at most {limit} on this server. A system administrator can change this in System › Settings › Limits.",
                self.files
            )
        } else {
            format!("Files may be at most {limit} on this server. Whoever runs it can raise REPOMEMO_MAX_UPLOAD_MB.")
        };
        ApiError::new(StatusCode::PAYLOAD_TOO_LARGE, "payload_too_large", message)
    }
}

/// The size a request says its body has, when it says.
fn declared_length(headers: &HeaderMap) -> Option<u64> {
    headers
        .get(header::CONTENT_LENGTH)
        .and_then(|value| value.to_str().ok())
        .and_then(|value| value.parse().ok())
}

/// Holds room among the uploads that arrive at once until it is dropped. One larger than all of it takes all, and waits for the
/// others to end.
pub(crate) fn hold_room(state: &AppState, bytes: u64) -> Result<tokio::sync::OwnedSemaphorePermit, ApiError> {
    let room = bytes.clamp(1, state.upload_gate_bytes.max(1));
    state
        .upload_gate
        .clone()
        .try_acquire_many_owned(u32::try_from(room.div_ceil(1024)).unwrap_or(u32::MAX))
        .map_err(|_| {
            let mut error = ApiError::new(
                StatusCode::SERVICE_UNAVAILABLE,
                "uploads_busy",
                "The server is receiving as many uploads as it can hold. Try again in a few seconds.",
            );
            error.retry_after = Some(5);
            error
        })
}

/// Streams an upload to a temporary file while it is hashed and counted, so a
/// large file is never held whole in memory: what is in memory is one chunk.
/// The bytes of uploads in flight are capped together (`REPOMEMO_UPLOAD_INFLIGHT_MB`):
/// past it the answer is `503` with `Retry-After`. The file stops at
/// `REPOMEMO_MAX_UPLOAD_MB` however it announces its size.
async fn receive_upload(
    state: &AppState,
    headers: &HeaderMap,
    filename: &str,
    body: Body,
) -> Result<ReceivedUpload, ApiError> {
    let allowed = UploadLimit::of(state, filename);
    let limit = allowed.bytes;
    let declared = declared_length(headers);
    if declared.is_some_and(|length| length > limit) {
        return Err(allowed.refusal());
    }
    // A body of unknown length is reserved at the largest size it may reach.
    let permit = hold_room(state, declared.unwrap_or(limit))?;
    let mut writer = state.storage.begin_staged_blob().await.map_err(ApiError::internal)?;
    let mut stream = body.into_data_stream();
    while let Some(chunk) = stream.next().await {
        let chunk = chunk.map_err(|_| ApiError::bad_request("The upload was interrupted."))?;
        if writer.size() + chunk.len() as u64 > limit {
            return Err(allowed.refusal());
        }
        writer.write(&chunk).await.map_err(ApiError::internal)?;
    }
    let staged = writer.finish().await.map_err(ApiError::internal)?;
    Ok(ReceivedUpload { staged, _room: permit })
}

pub(crate) async fn upload_artifact(
    subject: AuthenticatedSubject,
    State(state): State<AppState>,
    Path(workspace_id): Path<String>,
    headers: HeaderMap,
    body: Body,
) -> Result<(StatusCode, Json<SharedArtifactSummary>), ApiError> {
    require_workspace_write(&state, &subject, &workspace_id).await?;
    let requested_folder = headers
        .get("x-repomemo-folder-id")
        .and_then(|value| value.to_str().ok());
    let folder_id = validate_folder(&state, &workspace_id, requested_folder).await?;
    let filename = headers
        .get("x-repomemo-filename")
        .and_then(decode_filename_header)
        .filter(|value| !value.trim().is_empty())
        .ok_or_else(|| ApiError::bad_request("X-RepoMemo-Filename is required for uploads."))?;
    check_filename(&filename)?;
    // Images are accepted with no AI provider (V0.6.21): they are stored, previewed and found by name and path, and a
    // vision provider, when there is one, adds a description of what they show.
    // Check room against the declared length before reading, then count the upload only after the
    // actual bytes also fit. A rejected upload must not use up the hourly allowance.
    let declared = declared_length(&headers).unwrap_or(0);
    quotas::check_incoming(&state, &subject, &workspace_id, declared, false).await?;
    let received = receive_upload(&state, &headers, &filename, body).await?;
    store_upload(&state, &subject, workspace_id, filename, folder_id, received.staged).await
}

pub(crate) fn check_filename(filename: &str) -> Result<(), ApiError> {
    if filename.chars().count() > MAX_UPLOAD_FILENAME_CHARS || filename.chars().any(char::is_control) {
        return Err(ApiError::bad_request(format!(
            "File names must be at most {MAX_UPLOAD_FILENAME_CHARS} characters long, without control characters."
        )));
    }
    Ok(())
}

/// Makes evidence of a file that has arrived whole, in one request or in parts.
pub(crate) async fn store_upload(
    state: &AppState,
    subject: &AuthenticatedSubject,
    workspace_id: String,
    filename: String,
    folder_id: Option<String>,
    staged: StagedBlob,
) -> Result<(StatusCode, Json<SharedArtifactSummary>), ApiError> {
    quotas::check_incoming(state, subject, &workspace_id, staged.size_bytes, true).await?;
    let artifact = state
        .core
        .import_staged_upload(workspace_id.clone(), filename, staged)
        .await
        .map_err(map_core_error)?;
    // Start rendering the faithful preview now so it is ready when opened.
    state.converter.ensure(state.storage.clone(), artifact.clone());
    if folder_id.is_some() {
        state
            .storage
            .set_artifact_folder(&artifact.id, folder_id.as_deref())
            .await
            .map_err(map_storage_error)?;
    }
    record_workspace_activity(
        state,
        &workspace_id,
        &subject.user_id,
        "evidence_uploaded",
        "artifact",
        Some(&artifact.id),
        format!("Uploaded evidence: {}.", artifact.title),
    )
    .await;
    // Before the mail itself, whose reading says whether its attachments are files.
    if let Err(error) = store_attachments(state, subject, &artifact, folder_id.as_deref()).await {
        tracing::warn!(error = ?error, artifact_id = %artifact.id, "The attachments of a mail were not kept");
    }
    state.index_queue.enqueue(&artifact, Some(&subject.user_id));
    Ok((
        StatusCode::CREATED,
        Json(SharedArtifactSummary {
            summary: artifact,
            folder_id,
            repository_id: None,
        }),
    ))
}

/// Makes evidence of what came with a mail (V0.14.36), within the limits of an upload and in the mail's folder.
async fn store_attachments(
    state: &AppState,
    subject: &AuthenticatedSubject,
    mail: &ArtifactSummary,
    folder_id: Option<&str>,
) -> Result<(), ApiError> {
    let path = mail.path.to_ascii_lowercase();
    if path.ends_with(".mbox") || path.ends_with(".pst") {
        let (state, subject, mailbox) = (state.clone(), subject.clone(), mail.clone());
        let folder_id = folder_id.map(str::to_owned);
        tokio::spawn(async move { keep_mailbox(&state, &subject, &mailbox, folder_id.as_deref()).await });
        return Ok(());
    }
    if !path.ends_with(".eml") && !path.ends_with(".msg") {
        return Ok(());
    }
    keep_files_of(state, subject, mail, folder_id, None).await.map(|_| ())
}

/// Each message of a mailbox as a mail of its own, as a job that can be stopped (V0.14.58).
async fn keep_mailbox(
    state: &AppState,
    subject: &AuthenticatedSubject,
    mailbox: &ArtifactSummary,
    folder_id: Option<&str>,
) {
    let storage = &state.storage;
    let job = storage
        .create_job(&mailbox.workspace_id, None, "mailbox", "storing_messages", None)
        .await;
    let job = match job {
        Ok(job) => job,
        Err(error) => return tracing::warn!(error = ?error, artifact_id = %mailbox.id, "A mailbox was not read"),
    };
    let kept = keep_files_of(state, subject, mailbox, folder_id, Some(&job.id)).await;
    let stopped = storage.is_job_cancel_requested(&job.id).await.unwrap_or(false);
    let (status, done, message) = match &kept {
        Ok(_) if stopped => ("cancelled", 0, None),
        Ok(messages) => ("completed", messages.len(), None),
        Err(error) => ("failed", 0, Some(error.message.as_str())),
    };
    let ended = storage
        .update_indexing_job(&job.id, status, status, done as i64, message)
        .await;
    if let Err(error) = ended {
        tracing::warn!(error = ?error, artifact_id = %mailbox.id, "The end of reading a mailbox was not kept");
    }
    // The messages bring files of their own.
    for message in kept.unwrap_or_default() {
        if let Err(error) = keep_files_of(state, subject, &message, folder_id, None).await {
            tracing::warn!(error = ?error, artifact_id = %message.id, "The attachments of a mail were not kept");
        }
        state.index_queue.enqueue(&message, Some(&subject.user_id));
    }
}

/// The files inside a mail or a mailbox, stored beside it. Those of a mail are queued for indexing here.
async fn keep_files_of(
    state: &AppState,
    subject: &AuthenticatedSubject,
    mail: &ArtifactSummary,
    folder_id: Option<&str>,
    job_id: Option<&str>,
) -> Result<Vec<ArtifactSummary>, ApiError> {
    let mut files = state.core.mail_attachments(mail).await.map_err(map_core_error)?;
    files.retain(|file| file.bytes.len() as u64 <= UploadLimit::of(state, &file.name).bytes);
    let size = files.iter().map(|file| file.bytes.len() as u64).sum();
    quotas::check_incoming(state, subject, &mail.workspace_id, size, false).await?;
    if let Some(job_id) = job_id {
        let total = files.len() as i64;
        state
            .storage
            .set_job_progress_total(job_id, total)
            .await
            .map_err(map_storage_error)?;
    }
    let kept = state
        .core
        .keep_attachments(mail, files, job_id)
        .await
        .map_err(map_core_error)?;
    for file in &kept {
        state.converter.ensure(state.storage.clone(), file.clone());
        if folder_id.is_some() {
            let placed = state.storage.set_artifact_folder(&file.id, folder_id).await;
            placed.map_err(map_storage_error)?;
        }
        if job_id.is_none() {
            state.index_queue.enqueue(file, Some(&subject.user_id));
        }
    }
    Ok(kept)
}

/// The upload's file name. Clients percent-encode it so names outside ASCII
/// survive the header; a plain ASCII name is used as it is.
pub(crate) fn decode_filename_header(value: &HeaderValue) -> Option<String> {
    let raw = std::str::from_utf8(value.as_bytes()).ok()?;
    if !raw.contains('%') {
        return Some(raw.to_owned());
    }
    percent_decode(raw).or_else(|| Some(raw.to_owned()))
}

/// Decodes `%XX` escapes; `None` when an escape is malformed or the result
/// is not UTF-8.
pub(crate) fn percent_decode(value: &str) -> Option<String> {
    let bytes = value.as_bytes();
    let mut decoded = Vec::with_capacity(bytes.len());
    let mut index = 0;
    while index < bytes.len() {
        if bytes[index] == b'%' {
            let hex = value.get(index + 1..index + 3)?;
            decoded.push(u8::from_str_radix(hex, 16).ok()?);
            index += 3;
        } else {
            decoded.push(bytes[index]);
            index += 1;
        }
    }
    String::from_utf8(decoded).ok()
}

pub(crate) async fn get_artifact(
    subject: AuthenticatedSubject,
    State(state): State<AppState>,
    Path(artifact_id): Path<String>,
) -> Result<Json<ArtifactDetail>, ApiError> {
    // The summary and the rights first; the detail (and a document's reading) only for a caller who may see it.
    let summary = state
        .storage
        .get_artifact_summary(&artifact_id)
        .await
        .map_err(map_storage_error)?;
    let role = require_workspace_read(&state, &subject, &summary.workspace_id).await?;
    let mut artifact = state.core.get_artifact(artifact_id).await.map_err(map_core_error)?;
    // Stored chunks are an administrative view of the index. Everyone else
    // works with the artifact content and search results.
    if !capabilities_for_role(role, false).can_inspect_index {
        artifact.chunks.clear();
    }
    Ok(Json(artifact))
}

/// The items that name an artifact (issues, pull requests), and what the
/// artifact itself names.
pub(crate) async fn get_artifact_mentions(
    subject: AuthenticatedSubject,
    State(state): State<AppState>,
    Path(artifact_id): Path<String>,
) -> Result<Json<repomemo_domain::ArtifactMentions>, ApiError> {
    let summary = state
        .storage
        .get_artifact_summary(&artifact_id)
        .await
        .map_err(map_storage_error)?;
    require_workspace_read(&state, &subject, &summary.workspace_id).await?;
    state
        .core
        .artifact_mentions(&artifact_id)
        .await
        .map(Json)
        .map_err(map_core_error)
}

/// A repository file as it was at a commit (the one a citation names).
pub(crate) async fn get_artifact_at_commit(
    subject: AuthenticatedSubject,
    State(state): State<AppState>,
    Path((artifact_id, commit)): Path<(String, String)>,
) -> Result<Json<repomemo_domain::RepoFileAtCommit>, ApiError> {
    let summary = state
        .storage
        .get_artifact_summary(&artifact_id)
        .await
        .map_err(map_storage_error)?;
    require_workspace_read(&state, &subject, &summary.workspace_id).await?;
    state
        .core
        .repo_file_at_commit(&artifact_id, &commit)
        .await
        .map(Json)
        .map_err(map_core_error)
}

pub(crate) async fn list_artifact_chunks(
    subject: AuthenticatedSubject,
    State(state): State<AppState>,
    Path(artifact_id): Path<String>,
    Query(page): Query<ListPage>,
) -> Result<(HeaderMap, Json<Vec<Chunk>>), ApiError> {
    let summary = state
        .storage
        .get_artifact_summary(&artifact_id)
        .await
        .map_err(map_storage_error)?;
    require_workspace_admin(&state, &subject, &summary.workspace_id).await?;
    let listed = state
        .storage
        .list_chunks_for_artifact(&artifact_id)
        .await
        .map_err(map_storage_error)?;
    page.of(listed, |chunk| &chunk.id)
}

pub(crate) async fn update_artifact(
    subject: AuthenticatedSubject,
    State(state): State<AppState>,
    Path(artifact_id): Path<String>,
    Json(request): Json<UpdateArtifactRequest>,
) -> Result<Json<ArtifactSummary>, ApiError> {
    writable_artifact_summary(&state, &subject, &artifact_id).await?;
    repositories::ensure_not_repository_file(&state, &artifact_id).await?;
    let artifact = state
        .core
        .update_artifact_title(artifact_id, request.title)
        .await
        .map_err(map_core_error)?;
    record_workspace_activity(
        &state,
        &artifact.workspace_id,
        &subject.user_id,
        "artifact_updated",
        "artifact",
        Some(&artifact.id),
        format!("Renamed evidence to {}.", artifact.title),
    )
    .await;
    Ok(Json(artifact))
}

pub(crate) async fn delete_artifact(
    subject: AuthenticatedSubject,
    State(state): State<AppState>,
    Path(artifact_id): Path<String>,
) -> Result<StatusCode, ApiError> {
    let current = writable_artifact_summary(&state, &subject, &artifact_id).await?;
    repositories::ensure_not_repository_file(&state, &artifact_id).await?;
    let title = current.title;
    let workspace_id = current.workspace_id;
    state
        .core
        .delete_artifact_by(artifact_id.clone(), &subject.user_id)
        .await
        .map_err(map_core_error)?;
    record_workspace_activity(
        &state,
        &workspace_id,
        &subject.user_id,
        "artifact_deleted",
        "artifact",
        Some(&artifact_id),
        format!("Deleted evidence: {title}."),
    )
    .await;
    Ok(StatusCode::NO_CONTENT)
}

pub(crate) async fn get_artifact_lifecycle(
    subject: AuthenticatedSubject,
    State(state): State<AppState>,
    Path(artifact_id): Path<String>,
) -> Result<Json<ArtifactLifecycle>, ApiError> {
    readable_artifact_summary(&state, &subject, &artifact_id).await?;
    state
        .storage
        .get_artifact_lifecycle(&artifact_id)
        .await
        .map(Json)
        .map_err(map_storage_error)
}

pub(crate) async fn update_artifact_lifecycle(
    subject: AuthenticatedSubject,
    State(state): State<AppState>,
    Path(artifact_id): Path<String>,
    Json(request): Json<SaveArtifactLifecycleRequest>,
) -> Result<Json<ArtifactLifecycle>, ApiError> {
    let artifact = writable_artifact_summary(&state, &subject, &artifact_id).await?;
    let status = request.status.trim().to_ascii_lowercase();
    if !matches!(
        status.as_str(),
        "active" | "needs_review" | "verified" | "outdated" | "superseded"
    ) {
        return Err(ApiError::bad_request("Evidence lifecycle status is invalid."));
    }
    let review_note = request.review_note.trim().to_owned();
    if review_note.chars().count() > 5_000 {
        return Err(ApiError::bad_request("Evidence lifecycle note is too long."));
    }
    let owner_user_id = request.owner_user_id.filter(|value| !value.trim().is_empty());
    if let Some(owner_user_id) = owner_user_id.as_deref() {
        if state
            .storage
            .workspace_role_for_user(owner_user_id, &artifact.workspace_id)
            .await
            .map_err(map_storage_error)?
            .is_none()
        {
            return Err(ApiError::bad_request("Evidence owner must be a workspace member."));
        }
    }
    let superseded_by_artifact_id = request
        .superseded_by_artifact_id
        .filter(|value| !value.trim().is_empty());
    if status == "superseded" && superseded_by_artifact_id.is_none() {
        return Err(ApiError::bad_request(
            "Choose the replacement evidence before marking this item superseded.",
        ));
    }
    if let Some(replacement_id) = superseded_by_artifact_id.as_deref() {
        if replacement_id == artifact_id {
            return Err(ApiError::bad_request("Evidence cannot supersede itself."));
        }
        let replacement = state
            .storage
            .get_artifact_summary(replacement_id)
            .await
            .map_err(map_storage_error)?;
        if replacement.workspace_id != artifact.workspace_id {
            return Err(ApiError::bad_request(
                "Replacement evidence must belong to this workspace.",
            ));
        }
    }
    let lifecycle = state
        .storage
        .save_artifact_lifecycle(
            &artifact_id,
            &subject.user_id,
            SaveArtifactLifecycle {
                status: status.clone(),
                owner_user_id,
                review_note,
                superseded_by_artifact_id,
            },
        )
        .await
        .map_err(map_storage_error)?;
    record_workspace_activity(
        &state,
        &artifact.workspace_id,
        &subject.user_id,
        "evidence_lifecycle_updated",
        "artifact",
        Some(&artifact_id),
        format!("Updated evidence lifecycle for {} to {}.", artifact.title, status),
    )
    .await;
    Ok(Json(lifecycle))
}

/// What kind of document a file is, and why.
pub(crate) async fn get_artifact_kind(
    subject: AuthenticatedSubject,
    State(state): State<AppState>,
    Path(artifact_id): Path<String>,
) -> Result<Json<repomemo_domain::ArtifactKind>, ApiError> {
    readable_artifact_summary(&state, &subject, &artifact_id).await?;
    state
        .storage
        .artifact_kind(&artifact_id)
        .await
        .map(Json)
        .map_err(map_storage_error)
}

/// What a decision file says about itself, or nothing when the file holds no record (V0.11.297).
pub(crate) async fn get_artifact_decision(
    subject: AuthenticatedSubject,
    State(state): State<AppState>,
    Path(artifact_id): Path<String>,
) -> Result<Json<Option<repomemo_domain::DecisionRecord>>, ApiError> {
    readable_artifact_summary(&state, &subject, &artifact_id).await?;
    state
        .storage
        .decision_of(&artifact_id)
        .await
        .map(Json)
        .map_err(map_storage_error)
}

/// A writer sets what a file says as a decision: its status, when it was decided and by whom. Marking it superseded names
/// the decision that replaces it, and the file is marked replaced the way its lifecycle form does. Indexing leaves the
/// record alone afterwards.
pub(crate) async fn set_artifact_decision(
    subject: AuthenticatedSubject,
    State(state): State<AppState>,
    Path(artifact_id): Path<String>,
    Json(request): Json<SetDecisionRequest>,
) -> Result<Json<repomemo_domain::DecisionRecord>, ApiError> {
    let artifact = writable_artifact_summary(&state, &subject, &artifact_id).await?;
    let status = request.status.trim().to_ascii_lowercase();
    if !["proposed", "accepted", "superseded", "rejected"].contains(&status.as_str()) {
        return Err(ApiError::bad_request("That is not a status a decision has."));
    }
    let decided_on = request
        .decided_on
        .map(|day| day.trim().to_owned())
        .filter(|day| !day.is_empty());
    if let Some(day) = decided_on.as_deref() {
        if chrono::NaiveDate::parse_from_str(day, "%Y-%m-%d").is_err() {
            return Err(ApiError::bad_request("A decision's date is written 2026-03-01."));
        }
    }
    let deciders: Vec<String> = request
        .deciders
        .into_iter()
        .map(|name| name.trim().to_owned())
        .filter(|name| !name.is_empty())
        .take(20)
        .collect();
    if deciders.iter().any(|name| name.chars().count() > 80) {
        return Err(ApiError::bad_request("A decider's name is at most 80 characters."));
    }
    let lifecycle = state
        .storage
        .get_artifact_lifecycle(&artifact_id)
        .await
        .map_err(map_storage_error)?;
    if status == "superseded" {
        let successor = request
            .superseded_by_artifact_id
            .filter(|id| !id.trim().is_empty())
            .or(lifecycle.superseded_by_artifact_id.clone())
            .ok_or_else(|| ApiError::bad_request("Choose the decision that replaces this one."))?;
        let replacement = state
            .storage
            .get_artifact_summary(&successor)
            .await
            .map_err(map_storage_error)?;
        if replacement.workspace_id != artifact.workspace_id {
            return Err(ApiError::bad_request("The replacement must be in this workspace."));
        }
        state
            .storage
            .supersede_artifact(&artifact_id, &successor, Some(&subject.user_id))
            .await
            .map_err(map_storage_error)?;
    } else if lifecycle.status == "superseded" {
        if let Some(successor) = lifecycle.superseded_by_artifact_id.as_deref() {
            state
                .storage
                .restore_superseded(&artifact_id, successor, &subject.user_id)
                .await
                .map_err(map_storage_error)?;
        }
    }
    let record = repomemo_domain::DecisionRecord {
        status,
        decided_on,
        deciders,
        origin: "person".to_owned(),
    };
    state
        .storage
        .set_decision_by_person(&artifact_id, &record)
        .await
        .map_err(map_storage_error)?;
    record_workspace_activity(
        &state,
        &artifact.workspace_id,
        &subject.user_id,
        "decision_set",
        "artifact",
        Some(&artifact_id),
        format!("Set {} as {}.", artifact.title, record.status),
    )
    .await;
    Ok(Json(record))
}

/// A writer says what kind of document a file is. The rules leave it alone from then on.
pub(crate) async fn set_artifact_kind(
    subject: AuthenticatedSubject,
    State(state): State<AppState>,
    Path(artifact_id): Path<String>,
    Json(request): Json<SetArtifactKindRequest>,
) -> Result<Json<repomemo_domain::ArtifactKind>, ApiError> {
    use repomemo_domain::ArtifactType;
    let artifact = writable_artifact_summary(&state, &subject, &artifact_id).await?;
    let current = state
        .storage
        .artifact_kind(&artifact_id)
        .await
        .map_err(map_storage_error)?;
    if !current.changeable {
        return Err(ApiError::bad_request("This file's kind cannot be changed."));
    }
    let kind = match request.kind.as_str() {
        "document" => repomemo_api::plain_kind(&artifact.path),
        "decision" => ArtifactType::Decision,
        "runbook" => ArtifactType::Runbook,
        "incident" => ArtifactType::Incident,
        "api_spec" => ArtifactType::ApiSpec,
        _ => return Err(ApiError::bad_request("That is not a kind a file can have.")),
    };
    state
        .storage
        .set_artifact_kind(&artifact_id, &kind, &subject.user_id)
        .await
        .map_err(map_storage_error)?;
    record_workspace_activity(
        &state,
        &artifact.workspace_id,
        &subject.user_id,
        "evidence_kind_changed",
        "artifact",
        Some(&artifact_id),
        format!("Changed the kind of {}.", artifact.title),
    )
    .await;
    state
        .storage
        .artifact_kind(&artifact_id)
        .await
        .map(Json)
        .map_err(map_storage_error)
}

pub(crate) async fn list_artifact_lifecycle_events(
    subject: AuthenticatedSubject,
    State(state): State<AppState>,
    Path(artifact_id): Path<String>,
) -> Result<Json<Vec<ArtifactLifecycleEvent>>, ApiError> {
    readable_artifact_summary(&state, &subject, &artifact_id).await?;
    state
        .storage
        .list_artifact_lifecycle_events(&artifact_id)
        .await
        .map(Json)
        .map_err(map_storage_error)
}

/// Re-indexes one artifact. Answers `202 Accepted` with the job at once; the
/// file goes through the indexing queue (one place, one cap, one entry per file),
/// and its progress and result arrive on the job (`GET /v1/jobs/{id}`, the event
/// streams). Asking again while the job is waiting or running returns that job.
pub(crate) async fn index_artifact(
    subject: AuthenticatedSubject,
    State(state): State<AppState>,
    Path(artifact_id): Path<String>,
) -> Result<(StatusCode, Json<IndexingJobStatus>), ApiError> {
    writable_artifact_summary(&state, &subject, &artifact_id).await?;
    let job = state
        .index_queue
        .enqueue_manual(&artifact_id, &subject.user_id)
        .await
        .map_err(map_core_error)?;
    Ok((StatusCode::ACCEPTED, Json(job)))
}

/// Whether a workspace-wide re-index is among these jobs and still running.
fn workspace_reindex_running(jobs: &[IndexingJobStatus]) -> bool {
    jobs.iter().any(|job| {
        job.kind == "indexing"
            && job.stage == "chunking_workspace"
            && matches!(job.status.as_str(), "running" | "pending")
    })
}

/// Re-indexes the whole workspace. Administrators only. Answers `202 Accepted`
/// with the running job, whose progress is the number of files done out of the
/// stale ones; a second request while one runs is a `409`. The job can be
/// stopped with `POST /v1/jobs/{id}/cancel`.
pub(crate) async fn index_workspace(
    subject: AuthenticatedSubject,
    State(state): State<AppState>,
    Path(workspace_id): Path<String>,
) -> Result<(StatusCode, Json<IndexingJobStatus>), ApiError> {
    require_workspace_admin(&state, &subject, &workspace_id).await?;
    let job = start_workspace_index(&state, &subject.user_id, workspace_id).await?;
    Ok((StatusCode::ACCEPTED, Json(job)))
}

/// Starts a re-index of a whole workspace in `user_id`'s name and answers with its running job. The caller has checked
/// that they may.
pub(crate) async fn start_workspace_index(
    state: &AppState,
    user_id: &str,
    workspace_id: String,
) -> Result<IndexingJobStatus, ApiError> {
    let running = state
        .storage
        .list_workspace_jobs(&workspace_id, Some("indexing"), Some("running"), 50)
        .await
        .map_err(map_storage_error)?;
    if workspace_reindex_running(&running) {
        return Err(ApiError::conflict("A re-index of this workspace is already running."));
    }
    let pending = state
        .core
        .begin_index_workspace(workspace_id.clone())
        .await
        .map_err(map_core_error)?;
    state
        .storage
        .set_job_started_by(&pending.job.id, user_id)
        .await
        .map_err(map_storage_error)?;
    let job = pending.job.clone();
    let worker = state.clone();
    let actor = user_id.to_owned();
    tokio::spawn(async move {
        match worker.core.finish_index_workspace(pending).await {
            Ok(finished) => {
                worker.embedding_queue.request(&workspace_id);
                if finished.status == "completed" {
                    record_workspace_activity(
                        &worker,
                        &workspace_id,
                        &actor,
                        "workspace_indexed",
                        "workspace",
                        Some(&workspace_id),
                        "Indexed the workspace evidence.".to_owned(),
                    )
                    .await;
                }
            }
            Err(error) => tracing::warn!(error = %error, workspace_id = %workspace_id, "Workspace re-index failed"),
        }
    });
    Ok(job)
}

pub(crate) async fn list_workspace_jobs(
    subject: AuthenticatedSubject,
    State(state): State<AppState>,
    Path(workspace_id): Path<String>,
    Query(query): Query<JobsQuery>,
) -> Result<(HeaderMap, Json<Vec<IndexingJobStatus>>), ApiError> {
    require_workspace_read(&state, &subject, &workspace_id).await?;
    let limit = query.limit.unwrap_or(50).clamp(1, 200);
    let mut jobs = if let Some(cursor) = query.cursor.as_deref() {
        state
            .storage
            .list_workspace_jobs_after(
                &workspace_id,
                query.kind.as_deref(),
                query.status.as_deref(),
                cursor,
                limit + 1,
            )
            .await
    } else {
        state
            .storage
            .list_workspace_jobs(&workspace_id, query.kind.as_deref(), query.status.as_deref(), limit + 1)
            .await
    }
    .map_err(map_storage_error)?;
    let more = jobs.len() as i64 > limit;
    jobs.truncate(limit as usize);
    let mut headers = HeaderMap::new();
    if more {
        if let Some(last) = jobs.last() {
            headers.insert(
                HeaderName::from_static("x-next-cursor"),
                HeaderValue::try_from(&last.id).map_err(|_| ApiError::bad_request("Invalid cursor"))?,
            );
        }
    }
    Ok((headers, Json(jobs)))
}

pub(crate) async fn get_job(
    subject: AuthenticatedSubject,
    State(state): State<AppState>,
    Path(job_id): Path<String>,
) -> Result<Json<IndexingJobStatus>, ApiError> {
    let job = state
        .storage
        .get_job(&job_id)
        .await
        .map_err(map_storage_error)?
        .ok_or_else(|| ApiError::not_found("The job was not found."))?;
    require_workspace_read(&state, &subject, &job.workspace_id).await?;
    Ok(Json(job))
}

pub(crate) async fn cancel_job(
    subject: AuthenticatedSubject,
    State(state): State<AppState>,
    Path(job_id): Path<String>,
) -> Result<Json<IndexingJobStatus>, ApiError> {
    let job = state
        .storage
        .get_job(&job_id)
        .await
        .map_err(map_storage_error)?
        .ok_or_else(|| ApiError::not_found("The job was not found."))?;
    let role = require_workspace_write(&state, &subject, &job.workspace_id).await?;
    // The person who started a job, or an administrator. A job nobody started
    // (the server's own work, an older job) is an administrator's to stop.
    if !matches!(role, WorkspaceRole::Owner | WorkspaceRole::Admin) {
        let started_by = state.storage.job_started_by(&job_id).await.map_err(map_storage_error)?;
        if started_by.as_deref() != Some(subject.user_id.as_str()) {
            return Err(ApiError::forbidden());
        }
    }
    let updated = state
        .storage
        .request_job_cancel(&job_id)
        .await
        .map_err(map_storage_error)?;
    Ok(Json(updated))
}

/// Moves a folder, with its contents, below another folder or to the top level.
pub(crate) async fn move_folder(
    subject: AuthenticatedSubject,
    State(state): State<AppState>,
    Path((workspace_id, folder_id)): Path<(String, String)>,
    Json(request): Json<MoveFolderRequest>,
) -> Result<Json<Folder>, ApiError> {
    require_workspace_write(&state, &subject, &workspace_id).await?;
    validate_folder(&state, &workspace_id, Some(&folder_id)).await?;
    let parent_id = validate_folder(&state, &workspace_id, request.parent_id.as_deref()).await?;
    let folder = state
        .storage
        .move_folder(&folder_id, parent_id.as_deref())
        .await
        .map_err(map_storage_error)?;
    record_workspace_activity(
        &state,
        &workspace_id,
        &subject.user_id,
        "folder_moved",
        "folder",
        Some(&folder.id),
        format!("Moved folder {}.", folder.name),
    )
    .await;
    Ok(Json(folder))
}

/// The new parent a move is asked about; none is the top level.
#[derive(Debug, Deserialize)]
pub(crate) struct FolderMovePreviewQuery {
    parent_id: Option<String>,
}

/// What moving a folder would do, before it is done (V0.6.24): what is inside, what stays attached, where it would end up
/// and, when the move would be refused, why. Nothing is changed.
pub(crate) async fn preview_folder_move(
    subject: AuthenticatedSubject,
    State(state): State<AppState>,
    Path((workspace_id, folder_id)): Path<(String, String)>,
    Query(query): Query<FolderMovePreviewQuery>,
) -> Result<Json<repomemo_domain::FolderMovePreview>, ApiError> {
    require_workspace_write(&state, &subject, &workspace_id).await?;
    validate_folder(&state, &workspace_id, Some(&folder_id)).await?;
    let parent_id = validate_folder(&state, &workspace_id, query.parent_id.as_deref()).await?;
    state
        .storage
        .preview_folder_move(&folder_id, parent_id.as_deref())
        .await
        .map(Json)
        .map_err(map_storage_error)
}

const MAX_BULK_ARTIFACTS: usize = 200;

/// Moves, deletes or changes the evidence state of many files at once. Each
/// file is handled on its own, so one that cannot be (a repository file, a
/// file already gone) does not stop the others; the answer lists both.
pub(crate) async fn bulk_artifacts(
    subject: AuthenticatedSubject,
    State(state): State<AppState>,
    Path(workspace_id): Path<String>,
    Json(request): Json<BulkArtifactsRequest>,
) -> Result<Json<BulkArtifactsResponse>, ApiError> {
    require_workspace_write(&state, &subject, &workspace_id).await?;
    if request.artifact_ids.is_empty() || request.artifact_ids.len() > MAX_BULK_ARTIFACTS {
        return Err(ApiError::bad_request(format!(
            "Choose between 1 and {MAX_BULK_ARTIFACTS} files."
        )));
    }
    let folder_id = match request.action.as_str() {
        "move" => validate_folder(&state, &workspace_id, request.folder_id.as_deref()).await?,
        "delete" => None,
        "lifecycle" => {
            if !matches!(
                request.status.as_deref(),
                Some("active" | "needs_review" | "verified" | "outdated")
            ) {
                return Err(ApiError::bad_request(
                    "Choose active, needs_review, verified or outdated.",
                ));
            }
            None
        }
        _ => return Err(ApiError::bad_request("The action is move, delete or lifecycle.")),
    };
    let mut done = Vec::new();
    let mut failed = Vec::new();
    for artifact_id in &request.artifact_ids {
        let outcome: Result<(), ApiError> = async {
            let summary = state
                .storage
                .get_artifact_summary(artifact_id)
                .await
                .map_err(map_storage_error)?;
            if summary.workspace_id != workspace_id {
                return Err(ApiError::not_found("Artifact was not found."));
            }
            match request.action.as_str() {
                "move" => {
                    repositories::ensure_not_repository_file(&state, artifact_id).await?;
                    state
                        .storage
                        .move_artifact_to_folder(artifact_id, folder_id.as_deref())
                        .await
                        .map_err(map_storage_error)
                }
                "delete" => {
                    repositories::ensure_not_repository_file(&state, artifact_id).await?;
                    state
                        .core
                        .delete_artifact_by(artifact_id.clone(), &subject.user_id)
                        .await
                        .map_err(map_core_error)
                }
                _ => {
                    let current = state
                        .storage
                        .get_artifact_lifecycle(artifact_id)
                        .await
                        .map_err(map_storage_error)?;
                    state
                        .storage
                        .save_artifact_lifecycle(
                            artifact_id,
                            &subject.user_id,
                            SaveArtifactLifecycle {
                                status: request.status.clone().unwrap_or_default(),
                                owner_user_id: current.owner.map(|owner| owner.id),
                                review_note: current.review_note,
                                superseded_by_artifact_id: None,
                            },
                        )
                        .await
                        .map(|_| ())
                        .map_err(map_storage_error)
                }
            }
        }
        .await;
        match outcome {
            Ok(()) => done.push(artifact_id.clone()),
            Err(error) => failed.push(BulkFailure {
                artifact_id: artifact_id.clone(),
                message: error.message,
            }),
        }
    }
    if !done.is_empty() {
        let (action, verb) = match request.action.as_str() {
            "move" => ("evidence_moved", "Moved"),
            "delete" => ("artifact_deleted", "Deleted"),
            _ => ("evidence_lifecycle_updated", "Changed the state of"),
        };
        record_workspace_activity(
            &state,
            &workspace_id,
            &subject.user_id,
            action,
            "artifact",
            None,
            format!(
                "{verb} {} {}.",
                done.len(),
                if done.len() == 1 { "file" } else { "files" }
            ),
        )
        .await;
    }
    Ok(Json(BulkArtifactsResponse { done, failed }))
}

/// Uploads a new version of a file into the same artifact.
pub(crate) async fn upload_artifact_version(
    subject: AuthenticatedSubject,
    State(state): State<AppState>,
    Path(artifact_id): Path<String>,
    headers: HeaderMap,
    body: Body,
) -> Result<Json<SharedArtifactSummary>, ApiError> {
    let current = writable_artifact_summary(&state, &subject, &artifact_id).await?;
    let workspace_id = current.workspace_id;
    repositories::ensure_not_repository_file(&state, &artifact_id).await?;
    // The editor says which state of the file it started from; a file changed since is not overwritten (V0.6.4). The
    // check is repeated inside the write itself (V0.6.18), so a change that lands after this read still cannot be
    // overwritten. A client that names no state writes unchecked, which docs/API.md states.
    let expected = headers
        .get("x-repomemo-expected-updated-at")
        .and_then(|value| value.to_str().ok())
        .map(str::to_owned);
    if expected.as_deref().is_some_and(|seen| seen != current.updated_at) {
        return Err(ApiError::conflict(
            "This file was changed after you opened it. Reload it to see the newer version, then upload again.",
        ));
    }
    let filename = headers
        .get("x-repomemo-filename")
        .and_then(decode_filename_header)
        .filter(|value| !value.trim().is_empty())
        .ok_or_else(|| ApiError::bad_request("X-RepoMemo-Filename is required for uploads."))?;
    if filename.chars().count() > MAX_UPLOAD_FILENAME_CHARS || filename.chars().any(char::is_control) {
        return Err(ApiError::bad_request(
            "The file name is too long or has control characters.",
        ));
    }
    let declared = declared_length(&headers).unwrap_or(0);
    quotas::check_incoming(&state, &subject, &workspace_id, declared, false).await?;
    let received = receive_upload(&state, &headers, &filename, body).await?;
    quotas::check_incoming(&state, &subject, &workspace_id, received.staged.size_bytes, true).await?;
    let artifact = state
        .core
        .replace_artifact_version_staged_expecting(
            &artifact_id,
            &filename,
            received.staged,
            Some(&subject.user_id),
            expected.as_deref(),
        )
        .await
        .map_err(map_core_error)?;
    state.converter.ensure(state.storage.clone(), artifact.clone());
    record_workspace_activity(
        &state,
        &workspace_id,
        &subject.user_id,
        "artifact_updated",
        "artifact",
        Some(&artifact.id),
        format!("Uploaded a new version of {}.", artifact.title),
    )
    .await;
    state.index_queue.enqueue(&artifact, Some(&subject.user_id));
    let folder_id = None;
    Ok(Json(SharedArtifactSummary {
        summary: artifact,
        folder_id,
        repository_id: None,
    }))
}

/// Makes an earlier version of a file its current content again, as a new version (V0.3.8). The version
/// being replaced is kept like after any upload, so nothing is lost; the file is indexed again.
pub(crate) async fn restore_artifact_version(
    subject: AuthenticatedSubject,
    State(state): State<AppState>,
    Path((artifact_id, version)): Path<(String, i64)>,
) -> Result<Json<SharedArtifactSummary>, ApiError> {
    let current = writable_artifact_summary(&state, &subject, &artifact_id).await?;
    let workspace_id = current.workspace_id;
    repositories::ensure_not_repository_file(&state, &artifact_id).await?;
    // The restored content is a copy in the history's accounting: it counts against the allowance again.
    let versions = state
        .core
        .list_artifact_versions(&artifact_id)
        .await
        .map_err(map_core_error)?;
    let Some(wanted) = versions.iter().find(|candidate| candidate.version == version) else {
        return Err(ApiError::not_found("That version of this file was not found."));
    };
    quotas::check_incoming(&state, &subject, &workspace_id, wanted.size_bytes.max(0) as u64, false).await?;
    let artifact = state
        .core
        .restore_artifact_version(&artifact_id, version, Some(&subject.user_id))
        .await
        .map_err(map_core_error)?;
    state.converter.ensure(state.storage.clone(), artifact.clone());
    record_workspace_activity(
        &state,
        &workspace_id,
        &subject.user_id,
        "artifact_updated",
        "artifact",
        Some(&artifact.id),
        format!("Restored version {version} of {}.", artifact.title),
    )
    .await;
    state.index_queue.enqueue(&artifact, Some(&subject.user_id));
    Ok(Json(SharedArtifactSummary {
        summary: artifact,
        folder_id: None,
        repository_id: None,
    }))
}

#[derive(Debug, Deserialize)]
pub(crate) struct CompareVersionsQuery {
    from: i64,
    to: i64,
}

/// The summary of an artifact the caller may read. Every route that names an
/// artifact starts here: the summary is one row, and no document is read (and
/// no reader started) before the caller's rights are known.
pub(crate) async fn readable_artifact_summary(
    state: &AppState,
    subject: &AuthenticatedSubject,
    artifact_id: &str,
) -> Result<ArtifactSummary, ApiError> {
    let summary = state
        .storage
        .get_artifact_summary(artifact_id)
        .await
        .map_err(map_storage_error)?;
    require_workspace_read(state, subject, &summary.workspace_id).await?;
    Ok(summary)
}

/// The summary of an artifact the caller may change.
pub(crate) async fn writable_artifact_summary(
    state: &AppState,
    subject: &AuthenticatedSubject,
    artifact_id: &str,
) -> Result<ArtifactSummary, ApiError> {
    let summary = state
        .storage
        .get_artifact_summary(artifact_id)
        .await
        .map_err(map_storage_error)?;
    require_workspace_write(state, subject, &summary.workspace_id).await?;
    Ok(summary)
}

/// Every version of an uploaded file, the current one first.
pub(crate) async fn list_artifact_versions(
    subject: AuthenticatedSubject,
    State(state): State<AppState>,
    Path(artifact_id): Path<String>,
) -> Result<Json<Vec<repomemo_domain::ArtifactVersion>>, ApiError> {
    readable_artifact_summary(&state, &subject, &artifact_id).await?;
    state
        .core
        .list_artifact_versions(&artifact_id)
        .await
        .map(Json)
        .map_err(map_core_error)
}

/// The text of one version, current or earlier.
pub(crate) async fn get_artifact_version_text(
    subject: AuthenticatedSubject,
    State(state): State<AppState>,
    Path((artifact_id, version)): Path<(String, i64)>,
) -> Result<Json<repomemo_domain::ArtifactVersionText>, ApiError> {
    readable_artifact_summary(&state, &subject, &artifact_id).await?;
    state
        .core
        .artifact_version_text(&artifact_id, version)
        .await
        .map(Json)
        .map_err(map_core_error)
}

/// The owners `CODEOWNERS` names for a file, each with the workspace member it stands for (V0.3.15).
pub(crate) async fn get_artifact_code_owners(
    subject: AuthenticatedSubject,
    State(state): State<AppState>,
    Path(artifact_id): Path<String>,
) -> Result<Json<Vec<repomemo_domain::CodeOwnerMatch>>, ApiError> {
    readable_artifact_summary(&state, &subject, &artifact_id).await?;
    state
        .core
        .artifact_code_owners(&artifact_id)
        .await
        .map(Json)
        .map_err(map_core_error)
}

#[derive(Debug, Deserialize)]
pub(crate) struct ReviewRequestBody {
    /// The member asked: one of the owners `CODEOWNERS` names for the file.
    user_id: String,
    /// A line for the person; a default says why they are asked.
    #[serde(default)]
    note: String,
}

/// Asks a matched owner to review a file (V0.3.15). The request is a task assigned to them, for the file, so it
/// reaches them as any assignment does (the app, and mail as they chose) and is tracked with the other tasks.
pub(crate) async fn request_artifact_review(
    subject: AuthenticatedSubject,
    State(state): State<AppState>,
    Path(artifact_id): Path<String>,
    Json(request): Json<ReviewRequestBody>,
) -> Result<(StatusCode, Json<repomemo_domain::CollaborationTask>), ApiError> {
    let summary = writable_artifact_summary(&state, &subject, &artifact_id).await?;
    let note = request.note.trim().to_owned();
    if note.chars().count() > 1_000 {
        return Err(ApiError::bad_request("A note is 1,000 characters at most."));
    }
    // Only an owner the file's CODEOWNERS names, who is a member of this workspace, can be asked this way.
    let owners = state
        .core
        .artifact_code_owners(&artifact_id)
        .await
        .map_err(map_core_error)?;
    let Some(owner) = owners
        .iter()
        .find(|entry| entry.member.as_ref().is_some_and(|member| member.id == request.user_id))
    else {
        return Err(ApiError::bad_request(
            "Only a member of this workspace that CODEOWNERS names for this file can be asked to review it.",
        ));
    };
    let title = format!("Review {}", summary.path.chars().take(160).collect::<String>());
    let existing = state
        .storage
        .list_collaboration_tasks(&summary.workspace_id)
        .await
        .map_err(map_storage_error)?;
    if existing.iter().any(|task| {
        task.status != "done"
            && task.title == title
            && task.artifact_id.as_deref() == Some(artifact_id.as_str())
            && task
                .assignee
                .as_ref()
                .is_some_and(|assignee| assignee.id == request.user_id)
    }) {
        return Err(ApiError::new(
            StatusCode::CONFLICT,
            "review_already_requested",
            "This person has already been asked to review this file, and has not finished.",
        ));
    }
    let description = if note.is_empty() {
        format!(
            "Asked to review {} as an owner named in CODEOWNERS ({}).",
            summary.path, owner.owner
        )
    } else {
        note
    };
    let task = state
        .storage
        .create_collaboration_task(
            &summary.workspace_id,
            &subject.user_id,
            NewCollaborationTask {
                title,
                description,
                status: "open".to_owned(),
                priority: "medium".to_owned(),
                assignee_user_id: Some(request.user_id.clone()),
                artifact_id: Some(artifact_id.clone()),
                due_at: None,
                ..Default::default()
            },
        )
        .await
        .map_err(map_storage_error)?;
    notify_task_assignee(&state, &subject.user_id, &task).await;
    record_workspace_activity(
        &state,
        &summary.workspace_id,
        &subject.user_id,
        "task_created",
        "task",
        Some(&task.id),
        format!("Asked for a review of {}: {}.", summary.path, task.title),
    )
    .await;
    Ok((StatusCode::CREATED, Json(task)))
}

/// Two versions of a file compared line by line.
pub(crate) async fn compare_artifact_versions(
    subject: AuthenticatedSubject,
    State(state): State<AppState>,
    Path(artifact_id): Path<String>,
    Query(query): Query<CompareVersionsQuery>,
) -> Result<Json<repomemo_domain::VersionComparison>, ApiError> {
    readable_artifact_summary(&state, &subject, &artifact_id).await?;
    consume_heavy_quota(&state, &subject)?;
    state
        .core
        .compare_artifact_versions(&artifact_id, query.from, query.to)
        .await
        .map(Json)
        .map_err(map_core_error)
}

#[cfg(test)]
mod reindex_tests {
    use super::*;

    fn job(kind: &str, status: &str, stage: &str) -> IndexingJobStatus {
        IndexingJobStatus {
            id: "j".to_owned(),
            workspace_id: "w".to_owned(),
            source_id: None,
            kind: kind.to_owned(),
            status: status.to_owned(),
            stage: stage.to_owned(),
            progress_current: 0,
            progress_total: None,
            error_message: None,
            cancel_requested: false,
            created_at: String::new(),
            updated_at: String::new(),
            attempts: 1,
            next_attempt_at: None,
            artifact_id: None,
        }
    }

    #[test]
    fn only_a_running_whole_workspace_pass_blocks_another() {
        assert!(workspace_reindex_running(&[job(
            "indexing",
            "running",
            "chunking_workspace"
        )]));
        // A single file being indexed, a finished pass or another kind of job do not.
        assert!(!workspace_reindex_running(&[job(
            "indexing",
            "running",
            "extracting_text"
        )]));
        assert!(!workspace_reindex_running(&[job(
            "indexing",
            "completed",
            "chunked_workspace"
        )]));
        assert!(!workspace_reindex_running(&[job(
            "embedding",
            "running",
            "chunking_workspace"
        )]));
        assert!(!workspace_reindex_running(&[]));
    }
}
