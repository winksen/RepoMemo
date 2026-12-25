//! Whether the models in use are still offered (V0.13.9), and the keys still taken (V0.13.67). Once a day each connection that is on is asked for its model list, with its
//! key and nothing else; a catalog model the list no longer has is named under *Needs attention*, before a question finds out.
//! shortcut: what is new is not compared, since the last list is not kept; keep it when somebody asks what was added.

use std::{
    sync::{Mutex, PoisonError},
    time::Duration,
};

use crate::{scheduled, AppState};

pub(crate) const EVERY: Duration = Duration::from_secs(24 * 3600);
/// How long before a key ends somebody is reminded.
const REMINDER_DAYS: i64 = 7;
/// A server that has just started has other work.
const FIRST: Duration = Duration::from_secs(10 * 60);

static MISSING: Mutex<Vec<String>> = Mutex::new(Vec::new());

/// The models that are on and no longer offered, each with its connection.
pub(crate) fn problems() -> Vec<String> {
    MISSING.lock().unwrap_or_else(PoisonError::into_inner).clone()
}

pub(crate) fn start(state: AppState) -> tokio::task::JoinHandle<()> {
    tokio::spawn(async move {
        tokio::time::sleep(FIRST).await;
        loop {
            match missing(&state).await {
                Ok(found) => {
                    scheduled::ended(scheduled::MODELS, format!("{} to look at", found.len()));
                    *MISSING.lock().unwrap_or_else(PoisonError::into_inner) = found;
                }
                Err(error) => tracing::warn!(%error, "The model lists could not be compared"),
            }
            tokio::time::sleep(EVERY).await;
        }
    })
}

async fn missing(state: &AppState) -> anyhow::Result<Vec<String>> {
    let mut found = Vec::new();
    for connection in state.storage.list_cairn_connections().await? {
        if !connection.is_usable() {
            continue;
        }
        let models = state.storage.list_cairn_models(Some(&connection.id)).await?;
        let key = state.storage.cairn_connection_key(&connection.id).await?;
        let today = chrono::Utc::now().date_naive();
        found.extend(key_end(&connection.name, connection.key_ends_on.as_deref(), today));
        // One that cannot be reached, or that lists nothing, says nothing about its models.
        let address = Some(connection.base_url.as_str());
        let workspace = connection.key_workspace.as_deref();
        let Ok(listed) =
            repomemo_ai::list_connection_models(&connection.kind, address, key.as_deref(), workspace).await
        else {
            let report = repomemo_ai::probe_connection(&connection.kind, address, key.as_deref(), workspace).await;
            if report.is_ok_and(|report| report.key_accepted == Some(false)) {
                found.push(format!(
                    "{} refuses its key. Its models do not answer until another is entered.",
                    connection.name
                ));
            }
            continue;
        };
        let offered: Vec<&str> = listed.iter().map(|model| model.id.as_str()).collect();
        for model in models
            .iter()
            .filter(|model| model.enabled && !is_offered(&offered, &model.model_id))
        {
            let (name, id) = (&model.display_name, &model.model_id);
            found.push(format!(
                "{} no longer lists the model {name} ({id}). Choose another before it stops.",
                connection.name
            ));
        }
    }
    Ok(found)
}

/// What to say about the day a key ends: nothing until a week before.
fn key_end(name: &str, day: Option<&str>, today: chrono::NaiveDate) -> Option<String> {
    let day = chrono::NaiveDate::parse_from_str(day?, "%Y-%m-%d").ok()?;
    match (day - today).num_days() {
        left if left > REMINDER_DAYS => None,
        left if left < 0 => Some(format!(
            "The key of {name} ended on {day}. Enter another and its new day."
        )),
        _ => Some(format!("The key of {name} ends on {day}. Enter another before then.")),
    }
}

/// Gemini lists `models/<id>` and Ollama `<id>:latest` for what is asked for as `<id>`.
fn is_offered(listed: &[&str], model: &str) -> bool {
    listed.is_empty()
        || listed.iter().any(|id| {
            *id == model || id.strip_prefix("models/") == Some(model) || id.strip_suffix(":latest") == Some(model)
        })
}

#[cfg(test)]
mod tests {
    use super::{is_offered, key_end};

    #[test]
    fn a_key_is_spoken_of_from_a_week_before_its_end() {
        let today = chrono::NaiveDate::from_ymd_opt(2027, 1, 10).unwrap();
        assert_eq!(key_end("Claude", None, today), None);
        assert_eq!(key_end("Claude", Some("2027-01-18"), today), None);
        assert!(key_end("Claude", Some("2027-01-17"), today)
            .unwrap()
            .contains("ends on"));
        assert!(key_end("Claude", Some("2027-01-09"), today)
            .unwrap()
            .contains("ended on"));
    }

    #[test]
    fn a_model_is_offered_under_the_names_servers_give_it() {
        assert!(is_offered(&["models/gemini-x"], "gemini-x"));
        assert!(is_offered(&["bge-m3:latest"], "bge-m3"));
        assert!(is_offered(&[], "anything"), "a server that lists nothing says nothing");
        assert!(!is_offered(&["bge-m3:latest"], "bge"));
    }
}
