//! A CAIRN run that has started and not finished (V0.11.235, audit SA-18).
//!
//! The reservation is taken just before the model is called and held by a guard. The run's own code releases it once the run is
//! stored; a request that is dropped on the way (the person closes the tab, the proxy times out) never gets there, so the guard's
//! `Drop` releases it and counts the reserved tokens against the workspace, as the work may have used them.

use axum::http::StatusCode;
use repomemo_storage::StorageEngine;

use crate::{ApiError, AppState};

/// What a run is charged before it has an answer: a rough size of one answer with its context.
pub(crate) const RESERVED_TOKENS: i64 = 4_000;

/// The kind under which an interrupted run's reserved tokens are counted in the day's AI usage.
const INTERRUPTED_KIND: &str = "cairn_run_interrupted";

pub(crate) struct RunReservation {
    storage: StorageEngine,
    workspace_id: String,
    id: Option<String>,
}

impl RunReservation {
    /// Reserves a run for the person, or refuses with 429 when one of theirs has not finished.
    pub(crate) async fn take(state: &AppState, user_id: &str, workspace_id: &str) -> Result<Self, ApiError> {
        match state
            .storage
            .reserve_agent_run(user_id, workspace_id, RESERVED_TOKENS)
            .await
            .map_err(ApiError::internal)?
        {
            Some(id) => Ok(Self {
                storage: state.storage.clone(),
                workspace_id: workspace_id.to_owned(),
                id: Some(id),
            }),
            None => Err(ApiError::new(
                StatusCode::TOO_MANY_REQUESTS,
                "run_in_progress",
                "CAIRN is still answering your last message. Wait for it to finish, then ask again.",
            )),
        }
    }

    /// The run is stored: its real tokens count from now on, so the reservation goes.
    pub(crate) async fn finish(mut self) {
        if let Some(id) = self.id.take() {
            if let Err(error) = self.storage.release_agent_run(&id).await {
                tracing::warn!(error = %format!("{error:#}"), "A CAIRN run reservation could not be released");
            }
        }
    }
}

impl Drop for RunReservation {
    fn drop(&mut self) {
        let Some(id) = self.id.take() else {
            return;
        };
        let Ok(runtime) = tokio::runtime::Handle::try_current() else {
            return;
        };
        let storage = self.storage.clone();
        let workspace_id = std::mem::take(&mut self.workspace_id);
        runtime.spawn(async move {
            let _ = storage.release_agent_run(&id).await;
            let _ = storage
                .record_ai_tokens(&workspace_id, INTERRUPTED_KIND, RESERVED_TOKENS)
                .await;
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use repomemo_storage::StorageConfig;

    #[tokio::test]
    async fn a_dropped_request_releases_its_reservation() {
        let dir = std::env::temp_dir().join(format!("repomemo-reservation-{}", uuid::Uuid::new_v4()));
        let storage = StorageEngine::open(StorageConfig::new(dir.clone())).await.unwrap();
        let user = storage
            .create_user("dropped@example.com", "Dropped", "hash")
            .await
            .unwrap();
        let workspace = storage.create_workspace("Dropped runs").await.unwrap();
        let id = storage
            .reserve_agent_run(&user.id, &workspace.id, RESERVED_TOKENS)
            .await
            .unwrap()
            .unwrap();
        assert_eq!(storage.agent_run_reservation_count(&user.id).await.unwrap(), 1);
        {
            // The request future is dropped mid-run: the guard goes out of scope without \`finish\`.
            let _guard = RunReservation {
                storage: storage.clone(),
                workspace_id: workspace.id.clone(),
                id: Some(id),
            };
        }
        // The release runs on the runtime; give it a moment.
        for _ in 0..50 {
            if storage.agent_run_reservation_count(&user.id).await.unwrap() == 0 {
                break;
            }
            tokio::time::sleep(std::time::Duration::from_millis(20)).await;
        }
        assert_eq!(storage.agent_run_reservation_count(&user.id).await.unwrap(), 0);
        assert!(storage
            .reserve_agent_run(&user.id, &workspace.id, RESERVED_TOKENS)
            .await
            .unwrap()
            .is_some());
        let _ = std::fs::remove_dir_all(dir);
    }
}
