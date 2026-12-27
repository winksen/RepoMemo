//! The embedding model that runs in the server (V0.14.107): one download that an administrator asks for, checked against the hashes below,
//! into `models/potion-base-8M` of the data folder. A server without the internet takes the two files from there just the same.

use std::path::{Path, PathBuf};

use axum::extract::State;
use axum::Json;
use repomemo_ai::{BUILT_IN_MODEL, VECTORS_FILE, WORDS_FILE};
use serde::Serialize;
use sha2::{Digest, Sha256};

use crate::{
    system::{audit, require_cairn_admin, require_cairn_reader},
    ApiError, AppState, AuthenticatedSubject, ReadingSubject,
};

/// This version of the model and no other.
const FROM: &str = "https://huggingface.co/minishlab/potion-base-8M/resolve/bf8b056651a2c21b8d2565580b8569da283cab23";
/// Each file, its size and its SHA-256. The words come first: the model counts as present once its vectors are.
const FILES: [(&str, usize, &str); 2] = [
    (
        WORDS_FILE,
        219_690,
        "1394523a67ddd404a825428018c0582a6998bcfa044ecbcbf1f4d71adb94c61c",
    ),
    (
        VECTORS_FILE,
        30_236_760,
        "f65d0f325faadc1e121c319e2faa41170d3fa07d8c89abd48ca5358d9a223de2",
    ),
];
const REDIRECTS: usize = 4;

#[derive(Debug, Serialize)]
pub(crate) struct BuiltInModelView {
    name: String,
    /// The size of the download.
    bytes: i64,
    ready: bool,
}

fn view() -> Json<BuiltInModelView> {
    Json(BuiltInModelView {
        name: BUILT_IN_MODEL.to_owned(),
        bytes: FILES.iter().map(|(_, size, _)| *size as i64).sum(),
        ready: repomemo_ai::built_in().is_some(),
    })
}

pub(crate) fn folder(data_dir: &Path) -> PathBuf {
    data_dir.join("models").join(BUILT_IN_MODEL)
}

/// Reads the model at the start, when it is there.
pub(crate) fn load(data_dir: &Path) {
    if let Err(error) = repomemo_ai::load_built_in(&folder(data_dir)) {
        tracing::warn!(%error, "The built-in model could not be read; get it again under CAIRN");
    }
}

pub(crate) async fn get_built_in_model(
    ReadingSubject(subject): ReadingSubject,
) -> Result<Json<BuiltInModelView>, ApiError> {
    require_cairn_reader(&subject)?;
    Ok(view())
}

pub(crate) async fn download_built_in_model(
    subject: AuthenticatedSubject,
    State(state): State<AppState>,
) -> Result<Json<BuiltInModelView>, ApiError> {
    require_cairn_admin(&subject)?;
    let folder = folder(state.storage.data_dir());
    let failed = |problem: String| ApiError::bad_request(format!("The model could not be downloaded: {problem}"));
    for (name, size, hash) in FILES {
        let bytes = fetch(&state, format!("{FROM}/{name}"), size).await.map_err(failed)?;
        if format!("{:x}", Sha256::digest(&bytes)) != hash {
            return Err(failed(format!("{name} is not the file that was expected")));
        }
        keep(&folder, name, &bytes)
            .await
            .map_err(|error| failed(error.to_string()))?;
    }
    repomemo_ai::load_built_in(&folder).map_err(|error| failed(error.to_string()))?;
    let about = format!("Downloaded the built-in embedding model {BUILT_IN_MODEL}.");
    audit(&state, &subject, "built_in_model_downloaded", about).await;
    state.embedding_queue.resume_pending().await;
    Ok(view())
}

pub(crate) async fn remove_built_in_model(
    subject: AuthenticatedSubject,
    State(state): State<AppState>,
) -> Result<Json<BuiltInModelView>, ApiError> {
    require_cairn_admin(&subject)?;
    let folder = folder(state.storage.data_dir());
    for (name, ..) in FILES {
        match tokio::fs::remove_file(folder.join(name)).await {
            Err(error) if error.kind() != std::io::ErrorKind::NotFound => {
                return Err(ApiError::bad_request(format!(
                    "The model could not be removed: {error}"
                )));
            }
            _ => {}
        }
    }
    load(state.storage.data_dir());
    let about = format!("Removed the built-in embedding model {BUILT_IN_MODEL}.");
    audit(&state, &subject, "built_in_model_removed", about).await;
    Ok(view())
}

/// A whole file or none.
async fn keep(folder: &Path, name: &str, bytes: &[u8]) -> std::io::Result<()> {
    tokio::fs::create_dir_all(folder).await?;
    let unfinished = folder.join(format!("{name}.part"));
    tokio::fs::write(&unfinished, bytes).await?;
    tokio::fs::rename(unfinished, folder.join(name)).await
}

/// The file at `url`, of `size` bytes. The site answers with another address of its own, checked like the first.
async fn fetch(state: &AppState, mut url: String, size: usize) -> Result<Vec<u8>, String> {
    let plain = |error: reqwest::Error| error.without_url().to_string();
    for _ in 0..REDIRECTS {
        let client = state.outbound.pinned_client("RepoMemo", &url).await?;
        let mut answer = client.get(&url).send().await.map_err(plain)?;
        if answer.status().is_redirection() {
            let next = answer.headers().get("location").and_then(|next| next.to_str().ok());
            let next = next.and_then(|next| reqwest::Url::parse(&url).ok()?.join(next).ok());
            url = match next {
                Some(next) if next.scheme() == "https" => next.to_string(),
                _ => return Err("the site answered with an address that is not followed".to_owned()),
            };
            continue;
        }
        answer = answer.error_for_status().map_err(plain)?;
        let mut bytes = Vec::with_capacity(size);
        while let Some(piece) = answer.chunk().await.map_err(plain)? {
            bytes.extend_from_slice(&piece);
            if bytes.len() > size {
                return Err("the file is larger than expected".to_owned());
            }
        }
        return Ok(bytes);
    }
    Err("the site sent the request on too many times".to_owned())
}
