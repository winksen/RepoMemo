//! Whether the models in use are still offered (V0.13.9). Once a week each connection that is on is asked for its model list, with its
//! key and nothing else; a catalog model the list no longer has is named under *Needs attention*, before a question finds out.
//! shortcut: what is new is not compared, since the last list is not kept; keep it when somebody asks what was added.

use std::{
    sync::{Mutex, PoisonError},
    time::Duration,
};

use crate::{scheduled, AppState};

pub(crate) const WEEK: Duration = Duration::from_secs(7 * 24 * 3600);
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
                    scheduled::ended(scheduled::MODELS, format!("{} no longer offered", found.len()));
                    *MISSING.lock().unwrap_or_else(PoisonError::into_inner) = found;
                }
                Err(error) => tracing::warn!(%error, "The model lists could not be compared"),
            }
            tokio::time::sleep(WEEK).await;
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
        // One that cannot be reached, or that lists nothing, says nothing about its models.
        let address = Some(connection.base_url.as_str());
        let workspace = connection.key_workspace.as_deref();
        let Ok(listed) =
            repomemo_ai::list_connection_models(&connection.kind, address, key.as_deref(), workspace).await
        else {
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

/// Gemini lists `models/<id>` and Ollama `<id>:latest` for what is asked for as `<id>`.
fn is_offered(listed: &[&str], model: &str) -> bool {
    listed.is_empty()
        || listed.iter().any(|id| {
            *id == model || id.strip_prefix("models/") == Some(model) || id.strip_suffix(":latest") == Some(model)
        })
}

#[cfg(test)]
mod tests {
    use super::is_offered;

    #[test]
    fn a_model_is_offered_under_the_names_servers_give_it() {
        assert!(is_offered(&["models/gemini-x"], "gemini-x"));
        assert!(is_offered(&["bge-m3:latest"], "bge-m3"));
        assert!(is_offered(&[], "anything"), "a server that lists nothing says nothing");
        assert!(!is_offered(&["bge-m3:latest"], "bge"));
    }
}
