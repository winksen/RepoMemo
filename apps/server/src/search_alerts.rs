//! Alerts on saved searches (V0.14.125): once a day, a person is told what changed since the last look and matches.
//!
//! The search runs by words only, so no alert sends anything to an AI provider. It runs with the person's own right to read the
//! workspace; one who lost it is told nothing.

use chrono::{Duration, Utc};
use repomemo_domain::SearchRequest;
use repomemo_storage::NewSharedNotification;

use crate::AppState;

/// The files an alert names.
const NAMED: usize = 3;

/// Looks at the alerts that are a day old. Returns how many people were told.
pub(crate) async fn run_due(state: &AppState) -> anyhow::Result<usize> {
    let before = (Utc::now() - Duration::hours(24)).to_rfc3339();
    let mut told = 0;
    for (search_id, user_id, seen) in state.storage.due_search_alerts(&before).await? {
        // Claimed first: a second pass finds it taken.
        if !state.storage.claim_search_alert(&search_id, &user_id, &seen).await? {
            continue;
        }
        let search = state.storage.get_saved_search(&search_id).await?;
        if !search.shared && search.created_by.id != user_id {
            continue;
        }
        if state
            .storage
            .workspace_role_for_user(&user_id, &search.workspace_id)
            .await?
            .is_none()
        {
            continue;
        }
        let request = SearchRequest {
            workspace_id: search.workspace_id.clone(),
            query: search.query.clone(),
            artifact_types: search.artifact_types.clone(),
            languages: search.languages.clone(),
            source_ids: search.source_ids.clone(),
            limit: Some(100),
            modified_after: seen.get(..10).map(str::to_owned),
            ..Default::default()
        };
        let (found, _) = state.core.search_workspace_detailed(request, false).await?;
        // The day filter is by whole days: what changed earlier that day was already seen.
        let files: Vec<String> = found.iter().map(|hit| hit.artifact_id.clone()).collect();
        let changed = state.storage.artifact_changed_dates(&files).await?;
        let new: Vec<&str> = found
            .iter()
            .filter(|hit| {
                changed
                    .get(&hit.artifact_id)
                    .is_some_and(|at| at.as_str() > seen.as_str())
            })
            .map(|hit| hit.title.as_str())
            .collect();
        if new.is_empty() {
            continue;
        }
        let more = match new.len().saturating_sub(NAMED) {
            0 => String::new(),
            count => format!(" and {count} more"),
        };
        crate::profile::create_notification(
            state,
            NewSharedNotification {
                user_id,
                workspace_id: Some(search.workspace_id.clone()),
                notification_type: "search_alert".to_owned(),
                title: format!("New for “{}”", search.name),
                body: format!("{}{more}", new[..new.len().min(NAMED)].join(", ")),
                href: format!(
                    "/workspaces/{}/retrieval?q={}",
                    search.workspace_id,
                    urlencode(&search.query)
                ),
            },
        )
        .await;
        told += 1;
    }
    Ok(told)
}

fn urlencode(text: &str) -> String {
    text.bytes()
        .map(|byte| match byte {
            b'a'..=b'z' | b'A'..=b'Z' | b'0'..=b'9' | b'-' | b'_' | b'.' => (byte as char).to_string(),
            _ => format!("%{byte:02X}"),
        })
        .collect()
}
