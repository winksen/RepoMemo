//! Model servers already running on this computer (V0.11.255): Ollama, LM Studio and a llama.cpp server are asked for
//! their models on their usual ports, on loopback and nowhere else.

use std::time::Duration;

use serde::Serialize;
use serde_json::Value;

/// How long one server has to answer. One that is not there refuses at once.
const PATIENCE: Duration = Duration::from_millis(500);
/// The most of an answer that is read, and of model names that are passed on.
const MAX_BYTES: usize = 1024 * 1024;
const MAX_MODELS: usize = 200;

struct Server {
    name: &'static str,
    /// The kind of connection RepoMemo makes to it.
    kind: &'static str,
    base_url: &'static str,
    list_url: &'static str,
}

const SERVERS: [Server; 3] = [
    Server {
        name: "Ollama",
        kind: "ollama",
        base_url: "http://127.0.0.1:11434",
        list_url: "http://127.0.0.1:11434/api/tags",
    },
    Server {
        name: "LM Studio",
        kind: "openai_compatible",
        base_url: "http://127.0.0.1:1234/v1",
        list_url: "http://127.0.0.1:1234/v1/models",
    },
    Server {
        name: "llama.cpp",
        kind: "openai_compatible",
        base_url: "http://127.0.0.1:8080/v1",
        list_url: "http://127.0.0.1:8080/v1/models",
    },
];

#[derive(Debug, Serialize)]
pub struct Found {
    name: &'static str,
    kind: &'static str,
    base_url: &'static str,
    models: Vec<String>,
}

/// The model names in a server's answer: Ollama lists `models[].name`, the others `data[].id`.
pub fn model_names(kind: &str, answer: &Value) -> Vec<String> {
    let (list, field) = if kind == "ollama" {
        ("models", "name")
    } else {
        ("data", "id")
    };
    answer[list]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|model| model[field].as_str())
        .filter(|name| !name.is_empty() && name.len() <= 200 && !name.chars().any(char::is_control))
        .take(MAX_MODELS)
        .map(str::to_owned)
        .collect()
}

async fn ask(client: &reqwest::Client, server: &Server) -> Option<Found> {
    let response = client.get(server.list_url).send().await.ok()?;
    if !response.status().is_success() || response.content_length().is_some_and(|size| size > MAX_BYTES as u64) {
        return None;
    }
    let bytes = response.bytes().await.ok()?;
    if bytes.len() > MAX_BYTES {
        return None;
    }
    let models = model_names(server.kind, &serde_json::from_slice(&bytes).ok()?);
    (!models.is_empty()).then_some(Found {
        name: server.name,
        kind: server.kind,
        base_url: server.base_url,
        models,
    })
}

/// The model servers that answer on this computer, with what each offers.
#[tauri::command]
pub async fn probe_local_models() -> Result<Vec<Found>, String> {
    let client = reqwest::Client::builder()
        .no_proxy()
        .timeout(PATIENCE)
        .redirect(reqwest::redirect::Policy::none())
        .build()
        .map_err(|error| error.to_string())?;
    let [ollama, studio, llama] = &SERVERS;
    let (first, second, third) = tokio::join!(ask(&client, ollama), ask(&client, studio), ask(&client, llama));
    Ok([first, second, third].into_iter().flatten().collect())
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn each_kind_of_server_lists_its_models_its_own_way() {
        let ollama = json!({ "models": [{ "name": "llama3.2:3b" }, { "name": "nomic-embed-text" }] });
        assert_eq!(model_names("ollama", &ollama), ["llama3.2:3b", "nomic-embed-text"]);
        let compatible = json!({ "data": [{ "id": "qwen2.5-7b" }, { "id": "" }, { "other": 1 }] });
        assert_eq!(model_names("openai_compatible", &compatible), ["qwen2.5-7b"]);
        assert!(model_names("ollama", &json!("not a list")).is_empty());
    }

    #[test]
    fn every_server_asked_is_on_this_computer() {
        for server in &SERVERS {
            assert!(server.base_url.starts_with("http://127.0.0.1:"), "{}", server.name);
            assert!(server.list_url.starts_with("http://127.0.0.1:"), "{}", server.name);
        }
    }
}
