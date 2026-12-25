//! Connections of the model catalog (V0.9.76): reaching a model server without naming a model. The same endpoint policy as a
//! workspace's provider applies (allowed hosts, no redirects, no metadata services), and the key is only ever sent to the address
//! it was entered for. A report says whether the server answered and whether it took the key; it never carries the key or the
//! server's own words.

use anyhow::{bail, Result};
use serde::Serialize;
use serde_json::Value;
use std::time::Duration;

use crate::{
    check_provider_url, detect_model_traits, is_cloud_endpoint, provider_client, provider_from_settings, read_json,
    AiProvider, DEFAULT_BASE_URL, OPENROUTER_BASE_URL, UNREACHABLE,
};

/// What a connection test found.
#[derive(Debug, Clone, Serialize)]
pub struct ConnectionReport {
    /// The server answered.
    pub reachable: bool,
    /// Whether the server took the key; `None` when there is no key to try or the server was not reached.
    pub key_accepted: Option<bool>,
    /// How many models the server lists, when it lists them.
    pub model_count: Option<usize>,
    pub message: String,
}

/// The address requests go to, with the default of the kind filled in and the endpoint policy checked. Fails with a message that
/// says what is wrong with the kind or the address.
pub fn connection_base_url(kind: &str, base_url: Option<&str>) -> Result<String> {
    let (default_url, provider_path) = match kind {
        "ollama" => (DEFAULT_BASE_URL, ""),
        "openrouter" => (OPENROUTER_BASE_URL, "/api/v1"),
        "openai_compatible" => ("", crate::openai::OPENAI_COMPATIBLE_PATH),
        _ => bail!("A connection is an Ollama, OpenRouter or OpenAI-compatible server."),
    };
    let base_url = base_url
        .map(str::trim)
        .filter(|url| !url.is_empty())
        .unwrap_or(default_url)
        .trim_end_matches('/')
        .to_owned();
    if base_url.is_empty() {
        bail!("A base URL is required, for example https://api.example.com/v1.")
    }
    if !(base_url.starts_with("http://") || base_url.starts_with("https://")) {
        bail!("The base URL must start with http:// or https://.")
    }
    check_provider_url(&base_url, provider_path)?;
    Ok(base_url)
}

/// Whether what CAIRN sends to this connection leaves the device and the private network: always for OpenRouter, and for an
/// OpenAI-compatible server by its host. An Ollama server counts as local, as the endpoint policy keeps it so.
pub fn is_cloud_connection(kind: &str, base_url: Option<&str>) -> bool {
    is_cloud_endpoint(kind, base_url)
}

/// A model as a server lists it, with what the server says it can do; `None` where it does not say (V0.13.8).
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
pub struct ListedModel {
    pub id: String,
    pub context_tokens: Option<u32>,
    pub tools: Option<bool>,
    pub pictures: Option<bool>,
    pub reasoning: Option<bool>,
    /// What it costs for a million tokens, in millionths of a dollar, where the server says (V0.13.77).
    pub price_input: Option<i64>,
    pub price_output: Option<i64>,
    pub price_cached: Option<i64>,
}

/// Reads an entry under the names providers use: Claude and Mistral a `capabilities` object, OpenRouter the parameters and kinds of
/// input it takes, Kimi flags of their own.
fn listed_model(entry: &Value) -> Option<ListedModel> {
    let has = |list: &Value, name: &str| {
        let list = list.as_array()?;
        Some(list.iter().any(|item| item.as_str() == Some(name)))
    };
    let flag = |paths: &[&str]| paths.iter().find_map(|path| entry.pointer(path)?.as_bool());
    let parameters = &entry["supported_parameters"];
    // OpenRouter gives dollars for one token, as text; below nothing means that it varies.
    let price = |name: &str| {
        let dollars = entry["pricing"][name].as_str()?.parse::<f64>().ok()?;
        (0.0..=0.01).contains(&dollars).then(|| (dollars * 1e12).round() as i64)
    };
    Some(ListedModel {
        id: entry["id"].as_str().or_else(|| entry["name"].as_str())?.to_owned(),
        context_tokens: crate::openai::entry_context(entry),
        tools: flag(&["/capabilities/function_calling"]).or_else(|| has(parameters, "tools")),
        pictures: flag(&[
            "/capabilities/image_input/supported",
            "/capabilities/vision",
            "/supports_image_in",
        ])
        .or_else(|| has(&entry["architecture"]["input_modalities"], "image")),
        reasoning: flag(&[
            "/capabilities/thinking/supported",
            "/capabilities/reasoning",
            "/supports_reasoning",
        ])
        .or_else(|| has(parameters, "reasoning")),
        price_input: price("prompt"),
        price_output: price("completion"),
        price_cached: price("input_cache_read"),
    })
}

/// The models a server lists, or `None` for one that does not list them.
async fn listed_models(
    client: &reqwest::Client,
    kind: &str,
    base_url: &str,
    key: Option<&str>,
    workspace: Option<&str>,
) -> Result<(u16, Option<Vec<ListedModel>>)> {
    let (path, list) = if kind == "ollama" {
        ("/api/tags", "models")
    } else {
        (crate::openai::models_path(base_url), "data")
    };
    let mut request = client.get(format!("{base_url}{path}"));
    if crate::claude::is_claude(base_url) {
        request = crate::claude::with_key(request, key, workspace);
    } else if let Some(key) = key {
        request = crate::authorized(request, base_url, key);
        if crate::gpt::is_gpt(base_url) {
            request = crate::gpt::with_account(request, workspace);
        }
    }
    let response = request.send().await?;
    let status = response.status().as_u16();
    if !response.status().is_success() {
        return Ok((status, None));
    }
    let body: Value = read_json(response, "invalid model list").await?;
    let models = body[list].as_array();
    Ok((
        status,
        models.map(|entries| entries.iter().filter_map(listed_model).collect()),
    ))
}

/// Reaches a server and, with a key, tries it. A server that cannot be reached is a report, not an error.
pub async fn probe_connection(
    kind: &str,
    base_url: Option<&str>,
    api_key: Option<&str>,
    workspace: Option<&str>,
) -> Result<ConnectionReport> {
    let base_url = connection_base_url(kind, base_url)?;
    let key = api_key.map(str::trim).filter(|key| !key.is_empty());
    crate::current_key(key.unwrap_or_default())?;
    let client = provider_client(Duration::from_secs(20), is_cloud_endpoint(kind, Some(&base_url)))?;
    let unreachable = |error: &anyhow::Error| {
        tracing::warn!(error = %error, "A catalog connection test got no answer");
        ConnectionReport {
            reachable: false,
            key_accepted: None,
            model_count: None,
            message: UNREACHABLE.to_owned(),
        }
    };
    let (status, ids) = match listed_models(&client, kind, &base_url, key, workspace).await {
        Ok(listed) => listed,
        Err(error) => return Ok(unreachable(&error)),
    };
    if matches!(status, 401 | 403) {
        return Ok(ConnectionReport {
            reachable: true,
            key_accepted: Some(false),
            model_count: None,
            message: "The server rejected the key. Enter a valid key and save the connection again.".to_owned(),
        });
    }
    if status == 400 && workspace.is_none() && crate::claude::is_claude(&base_url) {
        return Ok(ConnectionReport {
            reachable: true,
            key_accepted: None,
            model_count: None,
            message: "Claude did not take the request. If the key is for a whole organization, enter its workspace ID."
                .to_owned(),
        });
    }
    // Azure and Amazon Bedrock have no list, and a wrong path answers the same.
    if status == 404 {
        return Ok(ConnectionReport {
            reachable: true,
            key_accepted: None,
            model_count: None,
            message: "The server answered, but has no list of models at this address. Add a model by its name and test it; if that fails too, check the address.".to_owned(),
        });
    }
    if !(200..300).contains(&status) {
        return Ok(ConnectionReport {
            reachable: true,
            key_accepted: None,
            model_count: None,
            message: format!(
                "The server answered with status {status}. Check the address; a redirect is not followed, so enter the final address."
            ),
        });
    }
    let model_count = ids.as_ref().map(Vec::len);
    let listed = match model_count {
        Some(count) => format!(" It lists {count} model{}.", if count == 1 { "" } else { "s" }),
        None => " It does not list its models.".to_owned(),
    };
    Ok(ConnectionReport {
        reachable: true,
        key_accepted: key.map(|_| true),
        model_count,
        message: format!(
            "The server answered{}.{listed}",
            if key.is_some() { " and took the key" } else { "" }
        ),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn abilities_are_read_as_each_provider_writes_them() {
        let read = |entry: Value| listed_model(&entry).unwrap();
        let claude = read(
            serde_json::json!({ "id": "c", "max_input_tokens": 1_000_000, "capabilities": {
            "image_input": { "supported": true }, "thinking": { "supported": true } } }),
        );
        assert_eq!((claude.context_tokens, claude.pictures), (Some(1_000_000), Some(true)));
        assert_eq!(
            (claude.reasoning, claude.tools),
            (Some(true), None),
            "it does not say tools"
        );
        let router = read(
            serde_json::json!({ "id": "o", "context_length": 32000, "supported_parameters": ["tools"],
            "architecture": { "input_modalities": ["text"] } }),
        );
        assert_eq!(
            (router.tools, router.pictures, router.reasoning),
            (Some(true), Some(false), Some(false))
        );
        let mistral = read(serde_json::json!({ "id": "m", "max_context_length": 128000,
            "capabilities": { "function_calling": true, "vision": false } }));
        assert_eq!((mistral.tools, mistral.pictures), (Some(true), Some(false)));
        let plain = read(serde_json::json!({ "name": "qwen3:8b" }));
        assert_eq!(
            plain,
            ListedModel {
                id: "qwen3:8b".to_owned(),
                ..Default::default()
            }
        );
    }

    #[test]
    fn the_prices_of_openrouter_are_read_for_a_million_tokens() {
        let entry = serde_json::json!({ "id": "a/b", "pricing": { "prompt": "0.000004", "completion": "0.00002", "input_cache_read": "-1" } });
        let listed = listed_model(&entry).unwrap();
        assert_eq!(
            (listed.price_input, listed.price_output, listed.price_cached),
            (Some(4_000_000), Some(20_000_000), None)
        );
    }

    #[test]
    fn a_connection_takes_the_default_address_of_its_kind_and_refuses_what_a_provider_refuses() {
        assert_eq!(connection_base_url("ollama", None).unwrap(), "http://127.0.0.1:11434");
        assert_eq!(
            connection_base_url("openrouter", Some("")).unwrap(),
            "https://openrouter.ai/api/v1"
        );
        assert!(
            connection_base_url("openai_compatible", None).is_err(),
            "no default address"
        );
        assert!(
            connection_base_url("anthropic", None).is_err(),
            "not a kind of connection"
        );
        assert!(connection_base_url("ollama", Some("ftp://127.0.0.1:11434")).is_err());
        assert!(connection_base_url("ollama", Some("http://user:pass@127.0.0.1:11434")).is_err());
        assert!(connection_base_url("openai_compatible", Some("http://169.254.169.254/v1")).is_err());
        // The server installs its host list at start; a test has none, so the built-in one is named here.
        assert!(
            crate::check_provider_url_for(
                "https://elsewhere.example/v1",
                crate::openai::OPENAI_COMPATIBLE_PATH,
                &crate::EndpointPolicy::built_in()
            )
            .is_err(),
            "outside the allowed hosts"
        );
    }

    #[test]
    fn locality_follows_the_kind_and_the_host() {
        assert!(is_cloud_connection("openrouter", None));
        assert!(!is_cloud_connection("ollama", Some("http://127.0.0.1:11434")));
        assert!(!is_cloud_connection(
            "openai_compatible",
            Some("http://192.168.1.4:8000/v1")
        ));
        assert!(is_cloud_connection(
            "openai_compatible",
            Some("https://api.example.com/v1")
        ));
    }
}

/// The models a server offers, by the name it knows them by (V0.9.77). A server that does not list its models, or cannot be reached,
/// is an error with a message that says so.
pub async fn list_connection_models(
    kind: &str,
    base_url: Option<&str>,
    api_key: Option<&str>,
    workspace: Option<&str>,
) -> Result<Vec<ListedModel>> {
    let base_url = connection_base_url(kind, base_url)?;
    let key = api_key.map(str::trim).filter(|key| !key.is_empty());
    crate::current_key(key.unwrap_or_default())?;
    let client = provider_client(Duration::from_secs(20), is_cloud_endpoint(kind, Some(&base_url)))?;
    let (status, ids) = match listed_models(&client, kind, &base_url, key, workspace).await {
        Ok(listed) => listed,
        Err(error) => {
            tracing::warn!(error = %error, "A catalog connection could not list its models");
            bail!("{UNREACHABLE}")
        }
    };
    if matches!(status, 401 | 403) {
        bail!("The server rejected the key.")
    }
    let mut ids =
        ids.ok_or_else(|| anyhow::anyhow!("The server does not list its models; add one by the name it knows it by."))?;
    ids.sort_by(|left, right| left.id.cmp(&right.id));
    ids.dedup_by(|left, right| left.id == right.id);
    Ok(ids)
}

/// What testing a model found (V0.9.77).
#[derive(Debug, Clone, Serialize)]
pub struct ModelReport {
    pub success: bool,
    pub message: String,
    /// `none`, `json` or `native`, for a text model that answered.
    pub tool_mode: Option<String>,
    pub context_tokens: Option<u32>,
    /// What was tried, in order, each with its result (V0.13.7).
    pub checks: Vec<ModelCheck>,
}

/// One thing a test tried.
#[derive(Debug, Clone, Serialize)]
pub struct ModelCheck {
    /// `answer`, `tools`, `pictures` or `embeddings`.
    pub name: &'static str,
    pub works: bool,
}

/// A white square of 32 by 32 pixels: enough to learn whether a model takes a picture at all.
const TEST_PICTURE: &str = "iVBORw0KGgoAAAANSUhEUgAAACAAAAAgCAIAAAD8GO2jAAAAJklEQVR42u3NMQ0AAAwDoPo33arYsQQMkB6LQCAQCAQCgUAg+BIMi1X0ptsIcT0AAAAASUVORK5CYII=";

/// Whether the model takes a picture. Only what it answers matters, not what it says.
async fn takes_pictures(provider: &crate::ConfiguredProvider) -> bool {
    use base64::Engine;
    let Ok(image_bytes) = base64::engine::general_purpose::STANDARD.decode(TEST_PICTURE) else {
        return false;
    };
    let request = crate::ImageAnalysisRequest {
        image_bytes,
        mime_type: "image/png".to_owned(),
        prompt: "Which color is this picture? Answer with one word.".to_owned(),
    };
    provider.analyze_image(request).await.is_ok()
}

/// Tries one model of a connection as a workspace's test of a provider does: a small request, and for a text model the tool mode and
/// context size it takes, which fill the catalog entry and which an administrator may correct.
pub async fn test_catalog_model(
    kind: &str,
    base_url: Option<&str>,
    api_key: Option<&str>,
    workspace: Option<&str>,
    model: &str,
    purpose: &str,
) -> Result<ModelReport> {
    let base_url = connection_base_url(kind, base_url)?;
    let settings = repomemo_domain::ProviderSettings {
        id: String::new(),
        workspace_id: None,
        provider_type: kind.to_owned(),
        name: "Catalog test".to_owned(),
        base_url: Some(base_url),
        model: Some(model.trim().to_owned()),
        embedding_model: (purpose == "embedding").then(|| model.trim().to_owned()),
        // Off, so the checks that only matter to a provider a workspace turns on (the acknowledgement) do not apply to a test.
        enabled: false,
        metadata: serde_json::json!({ "purpose": purpose, "key_workspace": workspace }),
        api_key: api_key.map(str::trim).filter(|key| !key.is_empty()).map(str::to_owned),
    };
    let provider = provider_from_settings(settings)?;
    if purpose == "embedding" {
        return Ok(
            match provider
                .embed(vec!["RepoMemo model test".to_owned()], serde_json::json!({}))
                .await
            {
                Ok(vectors) => ModelReport {
                    success: true,
                    message: format!(
                        "Embeddings work with {model} ({} dimensions).",
                        vectors.first().map_or(0, Vec::len)
                    ),
                    tool_mode: None,
                    context_tokens: None,
                    checks: vec![ModelCheck {
                        name: "embeddings",
                        works: true,
                    }],
                },
                Err(error) => {
                    tracing::warn!(error = %error, "A catalog embedding model test failed");
                    ModelReport {
                        success: false,
                        message:
                            "The model could not build embeddings. Check its name and that it is an embedding model."
                                .to_owned(),
                        tool_mode: None,
                        context_tokens: None,
                        checks: vec![ModelCheck {
                            name: "embeddings",
                            works: false,
                        }],
                    }
                }
            },
        );
    }
    let result = provider.test_connection().await?;
    let mut checks = vec![ModelCheck {
        name: "answer",
        works: result.success,
    }];
    if !result.success {
        return Ok(ModelReport {
            success: false,
            message: result.message,
            tool_mode: None,
            context_tokens: None,
            checks,
        });
    }
    let pictures = takes_pictures(&provider).await;
    if purpose != "text" {
        checks.push(ModelCheck {
            name: "pictures",
            works: pictures,
        });
        return Ok(ModelReport {
            success: pictures,
            message: if pictures {
                result.message
            } else {
                "The model answers, but it does not take pictures. Choose one that does for image descriptions."
                    .to_owned()
            },
            tool_mode: None,
            context_tokens: None,
            checks,
        });
    }
    let traits = detect_model_traits(&provider).await;
    checks.push(ModelCheck {
        name: "tools",
        works: traits.tool_mode != crate::ToolMode::None,
    });
    checks.push(ModelCheck {
        name: "pictures",
        works: pictures,
    });
    Ok(ModelReport {
        success: true,
        message: format!(
            "{} Tools: {} and a context of {} tokens.",
            result.message,
            traits.tool_mode.as_str(),
            traits.context_tokens
        ),
        tool_mode: Some(traits.tool_mode.as_str().to_owned()),
        context_tokens: Some(traits.context_tokens),
        checks,
    })
}
