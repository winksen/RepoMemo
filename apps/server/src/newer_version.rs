//! Whether a newer release is out (V0.12.186). Off until an administrator turns on *Look for newer versions*; then one request a day to
//! the releases of RepoMemo, that says nothing of this server: no version, no address and no count.

use std::{
    sync::{Arc, Mutex},
    time::Duration,
};

use crate::AppState;

const FEED: &str = "https://api.github.com/repos/repomemo/repomemo/releases/latest";
const EVERY: Duration = Duration::from_secs(24 * 3600);
/// How soon a server notices that the setting was turned on.
const LOOK: Duration = Duration::from_secs(60);
const MAX_ANSWER: usize = 1024 * 1024;

/// The newest release that was found to be newer than this server.
pub(crate) type Newer = Arc<Mutex<Option<String>>>;

pub(crate) fn start(state: AppState) -> tokio::task::JoinHandle<()> {
    tokio::spawn(async move {
        let mut asked: Option<tokio::time::Instant> = None;
        loop {
            if !state.settings().update_check {
                asked = None;
                keep(&state.newer_version, None);
            } else if asked.is_none_or(|asked| asked.elapsed() >= EVERY) {
                asked = Some(tokio::time::Instant::now());
                match latest(&state).await {
                    Ok(tag) => {
                        crate::scheduled::ended(crate::scheduled::NEWER_VERSION, format!("the newest is {tag}"));
                        keep(&state.newer_version, newer(&tag, env!("CARGO_PKG_VERSION")));
                    }
                    Err(problem) => {
                        tracing::warn!(%problem, "Could not look for a newer version; it is tried again tomorrow")
                    }
                }
            }
            tokio::time::sleep(LOOK).await;
        }
    })
}

fn keep(held: &Newer, version: Option<String>) {
    if let Ok(mut held) = held.lock() {
        *held = version;
    }
}

async fn latest(state: &AppState) -> Result<String, String> {
    // GitHub asks every caller for a name; this one is the same for all servers.
    let client = state.outbound.pinned_client("RepoMemo", FEED).await?;
    let mut answer = client
        .get(FEED)
        .send()
        .await
        .and_then(reqwest::Response::error_for_status)
        .map_err(|error| error.without_url().to_string())?;
    let mut body = Vec::new();
    while let Some(piece) = answer.chunk().await.map_err(|error| error.without_url().to_string())? {
        if body.len() + piece.len() > MAX_ANSWER {
            return Err("the answer is too long".to_owned());
        }
        body.extend_from_slice(&piece);
    }
    let release: serde_json::Value = serde_json::from_slice(&body).map_err(|error| error.to_string())?;
    let tag = release["tag_name"].as_str().ok_or("the answer names no release")?;
    Ok(tag.to_owned())
}

/// `v0.13.2` as its version when it is newer than `current`; anything else, a candidate too, is nothing to show.
fn newer(tag: &str, current: &str) -> Option<String> {
    let numbers = |version: &str| {
        let parts: Option<Vec<u32>> = version.split('.').map(|part| part.parse().ok()).collect();
        parts.filter(|parts| parts.len() == 3)
    };
    let version = tag.strip_prefix('v')?;
    (numbers(version)? > numbers(current)?).then(|| version.to_owned())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_a_later_release_is_newer() {
        assert_eq!(newer("v0.13.0", "0.12.186").as_deref(), Some("0.13.0"));
        assert_eq!(newer("v0.12.200", "0.12.186").as_deref(), Some("0.12.200"));
        for tag in ["v0.12.186", "v0.12.99", "v0.13.0-rc.1", "0.13.0", "v1", "", "v0.13.<b>"] {
            assert_eq!(newer(tag, "0.12.186"), None, "{tag}");
        }
    }
}
