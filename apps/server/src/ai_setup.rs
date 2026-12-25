//! AI connections and models declared in a file (V0.13.84), for a server that is set up without a browser. At each start what the file
//! names and the catalog lacks is added; what is there is left as administrators keep it, so a change made on the page stays.

use std::path::Path;

use anyhow::{Context, Result};
use repomemo_storage::{ModelPrices, NewCairnConnection, NewCairnModel, StorageEngine};
use serde::Deserialize;

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Declared {
    name: String,
    #[serde(default = "openai_compatible")]
    kind: String,
    #[serde(default)]
    base_url: Option<String>,
    /// The key, or `file:<name>` of `REPOMEMO_AI_KEY_DIR`.
    #[serde(default)]
    api_key: Option<String>,
    #[serde(default)]
    key_workspace: Option<String>,
    /// The operator confirms that what CAIRN sends to this address leaves the network; a cloud connection without it is added off.
    #[serde(default)]
    leaves_my_network: bool,
    #[serde(default)]
    models: Vec<DeclaredModel>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct DeclaredModel {
    model_id: String,
    #[serde(default = "text")]
    purpose: String,
    /// `native` unless said otherwise, for a text model.
    #[serde(default)]
    tool_mode: Option<String>,
    #[serde(default)]
    context_tokens: i64,
    #[serde(default)]
    prices: Option<ModelPrices>,
}

fn openai_compatible() -> String {
    "openai_compatible".to_owned()
}

fn text() -> String {
    "text".to_owned()
}

/// The connections the file declares. The error names the place in the file and repeats none of it, since keys may be there.
pub(crate) fn read_declared(path: &Path) -> Result<Vec<Declared>> {
    let written = std::fs::read(path).context("it could not be read")?;
    serde_json::from_slice(&written).map_err(|error| {
        anyhow::anyhow!(
            "it is not a list of connections, at line {} column {}",
            error.line(),
            error.column()
        )
    })
}

/// Adds what is missing. One that cannot be added is told in the log, and the others are.
pub(crate) async fn apply_declared(storage: &StorageEngine, path: &Path) -> Result<()> {
    for declared in read_declared(path)? {
        let name = declared.name.clone();
        match add_declared(storage, declared).await {
            Ok(0) => {}
            Ok(added) => {
                tracing::info!(connection = %name, added, "Added from the AI setup file");
            }
            Err(error) => {
                tracing::error!(connection = %name, error = %format!("{error:#}"), "The AI setup file could not be followed");
            }
        }
    }
    Ok(())
}

async fn add_declared(storage: &StorageEngine, declared: Declared) -> Result<usize> {
    let mut added = 0;
    let known = storage.list_cairn_connections().await?;
    let known = known.into_iter().find(|known| known.name == declared.name.trim());
    let connection = match known {
        Some(connection) => connection,
        None => {
            let base_url = repomemo_ai::connection_base_url(&declared.kind, declared.base_url.as_deref())?;
            let cloud = repomemo_ai::is_cloud_connection(&declared.kind, Some(&base_url));
            added += 1;
            let new = NewCairnConnection {
                key_workspace: declared.key_workspace,
                kind: declared.kind,
                name: declared.name,
                base_url,
                api_key: declared.api_key.filter(|key| !key.trim().is_empty()),
                locality: if cloud { "cloud" } else { "local" }.to_owned(),
                enabled: !cloud || declared.leaves_my_network,
            };
            storage
                .import_cairn_connection(new, cloud && declared.leaves_my_network)
                .await?
        }
    };
    let there = storage.list_cairn_models(Some(&connection.id)).await?;
    for model in declared.models {
        if there
            .iter()
            .any(|known| known.model_id == model.model_id && known.purpose == model.purpose)
        {
            continue;
        }
        let tools = if model.purpose == "text" { "native" } else { "none" };
        let made = storage
            .import_cairn_model(NewCairnModel {
                connection_id: connection.id.clone(),
                display_name: model
                    .model_id
                    .chars()
                    .take(repomemo_storage::CATALOG_NAME_CHARS)
                    .collect(),
                model_id: model.model_id,
                vision: model.purpose == "vision",
                purpose: model.purpose,
                tool_mode: model.tool_mode.unwrap_or_else(|| tools.to_owned()),
                context_tokens: model.context_tokens,
                evaluation: None,
                fallback_model_id: None,
                roles: None,
                enabled: true,
            })
            .await?;
        if let Some(prices) = model.prices {
            storage.set_cairn_model_prices(&made.id, prices).await?;
        }
        added += 1;
    }
    Ok(added)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn a_file_adds_what_is_missing_once_and_a_cloud_stays_off_until_it_is_confirmed() {
        let dir = std::env::temp_dir().join(format!("repomemo-ai-setup-{}", uuid::Uuid::new_v4()));
        let storage = StorageEngine::open(repomemo_storage::StorageConfig::new(dir.clone()))
            .await
            .unwrap();
        let file = dir.join("ai.json");
        let declared = r#"[
            { "name": "Ours", "kind": "ollama", "models": [{ "model_id": "qwen3" }] },
            { "name": "Claude", "base_url": "https://api.anthropic.com/v1", "api_key": "file:claude" }
        ]"#;
        std::fs::write(&file, declared).unwrap();
        apply_declared(&storage, &file).await.unwrap();
        apply_declared(&storage, &file).await.unwrap();
        let connections = storage.list_cairn_connections().await.unwrap();
        let states = connections
            .iter()
            .map(|connection| (connection.name.as_str(), connection.enabled))
            .collect::<Vec<_>>();
        assert_eq!(states, [("Claude", false), ("Ours", true)]);
        assert_eq!(storage.list_cairn_models(None).await.unwrap().len(), 1);

        std::fs::write(&file, r#"[{ "name": "x", "api_key": "secret-key", "typo": 1 }]"#).unwrap();
        let error = read_declared(&file).unwrap_err().to_string();
        assert!(error.contains("line 1") && !error.contains("secret-key"), "{error}");
        let _ = std::fs::remove_dir_all(dir);
    }
}
