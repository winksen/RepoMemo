//! Files that arrive in parts (V0.12.150), so that a dropped connection costs one part and not the whole file. A client begins an
//! upload with the file's name and size, sends the bytes in order, each part from where the server says it is, and ends it, when the
//! size and, if given, the SHA-256 are checked. What has arrived is kept for a day after the last part, over a restart too.

use std::collections::HashSet;
use std::sync::Mutex;

use axum::body::Body;
use repomemo_storage::PartedUpload;
use tokio::io::AsyncWriteExt;

use crate::artifacts::{check_filename, hold_room, store_upload, UploadLimit};
use crate::*;

/// The most one part holds. The web app sends 8 MiB.
const PART_MAX_BYTES: u64 = 64 * 1024 * 1024;
/// Unfinished uploads one person may have.
const UNFINISHED_MAX: usize = 20;

/// The uploads a part is being written to: two requests must not add to one file.
static WRITING: Mutex<Option<HashSet<String>>> = Mutex::new(None);

struct Writing(String);

impl Writing {
    fn begin(upload_id: &str) -> Result<Self, ApiError> {
        let mut writing = WRITING.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
        if writing.get_or_insert_default().insert(upload_id.to_owned()) {
            return Ok(Self(upload_id.to_owned()));
        }
        Err(ApiError::conflict(
            "A part of this upload is still arriving. Ask how much has arrived and go on from there.",
        ))
    }
}

impl Drop for Writing {
    fn drop(&mut self) {
        let mut writing = WRITING.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
        writing.get_or_insert_default().remove(&self.0);
    }
}

#[derive(Debug, Deserialize)]
pub(crate) struct BeginUploadRequest {
    filename: String,
    size_bytes: u64,
    folder_id: Option<String>,
}

#[derive(Debug, Deserialize)]
pub(crate) struct PartQuery {
    /// Where the part begins, which is how many bytes have arrived.
    offset: u64,
}

#[derive(Debug, Default, Deserialize)]
pub(crate) struct FinishUploadRequest {
    /// The SHA-256 of the whole file, in hexadecimal, when the client knows it.
    sha256: Option<String>,
}

#[derive(Debug, Serialize)]
pub(crate) struct UploadProgress {
    id: String,
    size_bytes: u64,
    received_bytes: u64,
    part_max_bytes: u64,
}

impl UploadProgress {
    fn new(id: String, size_bytes: u64, received_bytes: u64) -> Json<Self> {
        Json(Self {
            id,
            size_bytes,
            received_bytes,
            part_max_bytes: PART_MAX_BYTES,
        })
    }
}

pub(crate) async fn begin_upload(
    subject: AuthenticatedSubject,
    State(state): State<AppState>,
    Path(workspace_id): Path<String>,
    Json(request): Json<BeginUploadRequest>,
) -> Result<(StatusCode, Json<UploadProgress>), ApiError> {
    require_workspace_write(&state, &subject, &workspace_id).await?;
    let folder_id = validate_folder(&state, &workspace_id, request.folder_id.as_deref()).await?;
    if request.filename.trim().is_empty() || request.size_bytes == 0 {
        return Err(ApiError::bad_request(
            "An upload needs a file name and a size above zero.",
        ));
    }
    check_filename(&request.filename)?;
    let allowed = UploadLimit::of(&state, &request.filename);
    if request.size_bytes > allowed.bytes {
        return Err(allowed.refusal());
    }
    quotas::check_incoming(&state, &subject, &workspace_id, request.size_bytes, false).await?;
    let upload = PartedUpload {
        workspace_id,
        user_id: subject.user_id.clone(),
        filename: request.filename,
        folder_id,
        size_bytes: request.size_bytes,
    };
    let id = state
        .storage
        .begin_parted_upload(&upload, UNFINISHED_MAX)
        .await
        .map_err(ApiError::internal)?
        .ok_or_else(|| {
            ApiError::conflict(format!(
                "You have {UNFINISHED_MAX} unfinished uploads. Finish or cancel one, or wait a day for them to go."
            ))
        })?;
    Ok((StatusCode::CREATED, UploadProgress::new(id, upload.size_bytes, 0)))
}

/// The upload, for the person who began it and may still write there.
async fn own_upload(
    state: &AppState,
    subject: &AuthenticatedSubject,
    workspace_id: &str,
    upload_id: &str,
) -> Result<(PartedUpload, u64), ApiError> {
    require_workspace_write(state, subject, workspace_id).await?;
    state
        .storage
        .parted_upload(upload_id)
        .await
        .map_err(ApiError::internal)?
        .filter(|(upload, _)| upload.workspace_id == workspace_id && upload.user_id == subject.user_id)
        .ok_or_else(|| ApiError::not_found("This upload was finished, cancelled or left for a day. Begin it again."))
}

pub(crate) async fn upload_progress(
    subject: AuthenticatedSubject,
    State(state): State<AppState>,
    Path((workspace_id, upload_id)): Path<(String, String)>,
) -> Result<Json<UploadProgress>, ApiError> {
    let (upload, received) = own_upload(&state, &subject, &workspace_id, &upload_id).await?;
    Ok(UploadProgress::new(upload_id, upload.size_bytes, received))
}

/// Adds the next part. What arrived before a connection broke stays, so the answer to "how much has arrived" is where to go on.
pub(crate) async fn upload_part(
    subject: AuthenticatedSubject,
    State(state): State<AppState>,
    Path((workspace_id, upload_id)): Path<(String, String)>,
    Query(query): Query<PartQuery>,
    body: Body,
) -> Result<Json<UploadProgress>, ApiError> {
    let _writing = Writing::begin(&upload_id)?;
    let (upload, mut received) = own_upload(&state, &subject, &workspace_id, &upload_id).await?;
    if query.offset != received {
        return Err(ApiError::conflict(format!(
            "{received} bytes of this upload have arrived; the next part begins there."
        )));
    }
    let end = upload.size_bytes.min(received + PART_MAX_BYTES);
    let _room = hold_room(&state, end - received)?;
    let mut parts = state.storage.open_parts(&upload_id).await.map_err(ApiError::internal)?;
    let mut stream = body.into_data_stream();
    while let Some(chunk) = stream.next().await {
        let Ok(chunk) = chunk else {
            parts.flush().await.map_err(ApiError::internal)?;
            return Err(ApiError::bad_request("The part was interrupted."));
        };
        if received + chunk.len() as u64 > end {
            parts.flush().await.map_err(ApiError::internal)?;
            return Err(ApiError::new(
                StatusCode::PAYLOAD_TOO_LARGE,
                "payload_too_large",
                format!("A part holds at most {PART_MAX_BYTES} bytes, and all of them together the size the upload began with."),
            ));
        }
        parts.write_all(&chunk).await.map_err(ApiError::internal)?;
        received += chunk.len() as u64;
    }
    parts.flush().await.map_err(ApiError::internal)?;
    Ok(UploadProgress::new(upload_id, upload.size_bytes, received))
}

pub(crate) async fn finish_upload(
    subject: AuthenticatedSubject,
    State(state): State<AppState>,
    Path((workspace_id, upload_id)): Path<(String, String)>,
    Json(request): Json<FinishUploadRequest>,
) -> Result<(StatusCode, Json<SharedArtifactSummary>), ApiError> {
    let _writing = Writing::begin(&upload_id)?;
    let (upload, received) = own_upload(&state, &subject, &workspace_id, &upload_id).await?;
    if received != upload.size_bytes {
        return Err(ApiError::conflict(format!(
            "{received} of {} bytes of this upload have arrived; send the rest first.",
            upload.size_bytes
        )));
    }
    let folder_id = validate_folder(&state, &workspace_id, upload.folder_id.as_deref()).await?;
    let staged = state
        .storage
        .finish_parted_upload(&upload_id)
        .await
        .map_err(ApiError::internal)?;
    if request
        .sha256
        .is_some_and(|expected| !expected.eq_ignore_ascii_case(&staged.content_hash))
    {
        return Err(ApiError::bad_request(
            "What arrived is not the file that was sent: its SHA-256 is another. Upload it again.",
        ));
    }
    store_upload(&state, &subject, workspace_id, upload.filename, folder_id, staged).await
}

pub(crate) async fn cancel_upload(
    subject: AuthenticatedSubject,
    State(state): State<AppState>,
    Path((workspace_id, upload_id)): Path<(String, String)>,
) -> Result<StatusCode, ApiError> {
    let _writing = Writing::begin(&upload_id)?;
    own_upload(&state, &subject, &workspace_id, &upload_id).await?;
    state
        .storage
        .drop_parted_upload(&upload_id)
        .await
        .map_err(ApiError::internal)?;
    Ok(StatusCode::NO_CONTENT)
}
