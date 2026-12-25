//! A provider for any server that speaks the OpenAI API: OpenAI, Mistral, Groq, Together, vLLM,
//! LM Studio, the llama.cpp server and others. The base URL, an optional key and the model are
//! all it needs. Text goes through `/chat/completions` and vectors through `/embeddings`.

use std::collections::BTreeSet;
use std::sync::{Mutex, PoisonError};
use std::time::Duration;

use anyhow::{bail, Context, Result};
use base64::{engine::general_purpose::STANDARD, Engine};
use repomemo_domain::{ProviderSettings, ProviderTestResult};
use serde_json::{json, Value};

use crate::chat::{openai_ending, with_ending};
use crate::{
    checked, ensure_embeddings, error_message, is_cloud_endpoint, llm_rerank, provider_client, read_body_limited,
    read_json, unreachable_result, validate_settings, AiProvider, ChatRequest, ChatResponse, GenerateRequest,
    ImageAnalysisRequest, ProviderHttpError, MAX_RESPONSE_BYTES,
};
use crate::{gpt, openrouter_chat_body, openrouter_chat_response};

/// The path OpenAI-compatible servers put their API under.
pub(crate) const OPENAI_COMPATIBLE_PATH: &str = "/v1";

/// Settings some models refuse: Claude, Kimi and GPT's reasoning models a temperature, the last also `max_tokens`, and GPT models that
/// do not reason a `reasoning`. Many compatible servers know no effort or no shape.
const REFUSABLE: [&str; 5] = [
    "temperature",
    "max_tokens",
    "reasoning",
    "reasoning_effort",
    "response_format",
];

/// Whether a refusal in the provider's words is about this setting: some name what it does and not its field.
fn names_setting(detail: &str, setting: &str) -> bool {
    detail.contains(setting)
        || match setting {
            "reasoning_effort" => detail.to_lowercase().contains("thinking level"),
            "response_format" => detail.contains("json_schema"),
            _ => false,
        }
}

/// What each model refused, by address and model, so that only the first request is made twice.
static REFUSED: Mutex<BTreeSet<(String, &'static str)>> = Mutex::new(BTreeSet::new());

/// The setting of `body` a refusal names, if it names one.
fn refused_setting(body: &Value, error: &anyhow::Error) -> Option<&'static str> {
    let refusal = error
        .downcast_ref::<ProviderHttpError>()
        .filter(|refusal| matches!(refusal.status, 400 | 422))?;
    REFUSABLE
        .into_iter()
        .find(|setting| body.get(setting).is_some() && names_setting(&refusal.detail, setting))
}

fn leave_out(body: &mut Value, setting: &str) {
    let Some(fields) = body.as_object_mut() else { return };
    if fields.remove(setting).is_some() && setting == "max_tokens" {
        // The limit's newer name. A reasoning model spends part of it before it writes a word.
        fields.insert("max_completion_tokens".to_owned(), json!(2048));
    }
}

/// Where a server lists its models. Claude's API gives twenty at a time unless it is asked for more.
pub(crate) fn models_path(base_url: &str) -> &'static str {
    if base_url.starts_with("https://api.anthropic.com/") {
        "/models?limit=1000"
    } else {
        "/models"
    }
}

/// Whether a listed id is this model: Gemini lists `models/<id>` and takes the id alone.
fn is_model(listed: &str, model: &str) -> bool {
    listed == model || listed.strip_prefix("models/") == Some(model)
}

#[derive(Debug, Clone)]
pub struct OpenAiCompatibleProvider {
    settings: ProviderSettings,
    client: reqwest::Client,
    base_url: String,
    model: String,
    api_key: Option<String>,
}

impl OpenAiCompatibleProvider {
    pub fn from_settings(settings: ProviderSettings) -> Result<Self> {
        validate_settings(&settings)?;
        // A cloud model that reasons first can take minutes before it says a word.
        let cloud = is_cloud_endpoint(&settings.provider_type, settings.base_url.as_deref());
        let patience = Duration::from_secs(if cloud { 300 } else { 90 });
        let api_key = settings
            .api_key
            .as_deref()
            .map(str::trim)
            .filter(|key| !key.is_empty())
            .map(str::to_owned);
        crate::current_key(api_key.as_deref().unwrap_or_default())?;
        Ok(Self {
            base_url: settings
                .base_url
                .as_deref()
                .unwrap_or_default()
                .trim()
                .trim_end_matches('/')
                .to_owned(),
            model: settings.model.as_deref().unwrap_or_default().trim().to_owned(),
            api_key,
            client: provider_client(patience, cloud).context("failed to configure the AI client")?,
            settings,
        })
    }

    fn request(&self, method: reqwest::Method, path: &str) -> reqwest::RequestBuilder {
        let url = match path.starts_with("https://") {
            true => path.to_owned(),
            false => format!("{}{}", self.base_url, path),
        };
        let mut request = self.client.request(method, url);
        if gpt::is_gpt(&self.base_url) {
            request = gpt::with_account(request, self.settings.metadata["key_workspace"].as_str());
        }
        match &self.api_key {
            Some(key) => crate::authorized(request, &self.base_url, key),
            None => request,
        }
    }

    /// A server of one's own that is busy is left to the fallback model at once.
    fn is_cloud(&self) -> bool {
        is_cloud_endpoint(&self.settings.provider_type, Some(&self.base_url))
    }

    /// What this endpoint is called to a person: it can be a machine of their own.
    fn label(&self) -> &'static str {
        "the OpenAI-compatible provider"
    }

    async fn completion(&self, body: Value, action: &str) -> Result<Value> {
        let response = self.post("/chat/completions", body, action).await?;
        self.answer_of(response).await
    }

    /// The same through OpenAI's own API (V0.13.28).
    async fn respond(&self, body: Value, action: &str) -> Result<Value> {
        let response = self.post("/responses", body, action).await?;
        gpt::whole(
            &read_body_limited(response, MAX_RESPONSE_BYTES)
                .await
                .context("the connection to OpenAI broke off")?,
        )
    }

    async fn post(&self, path: &str, mut body: Value, action: &str) -> Result<reqwest::Response> {
        let key = format!("{} {}", self.base_url, self.model);
        for setting in REFUSABLE {
            let known = REFUSED.lock().unwrap_or_else(PoisonError::into_inner);
            if known.contains(&(key.clone(), setting)) {
                leave_out(&mut body, setting);
            }
        }
        // Each turn leaves one setting out or waits, and the waits have an end.
        let mut waited = 0;
        loop {
            let response = self
                .request(reqwest::Method::POST, path)
                .json(&body)
                .send()
                .await
                .with_context(|| format!("could not reach {}", self.label()))?;
            match checked(response, action).await {
                Ok(response) => return Ok(response),
                Err(error) => {
                    if self.is_cloud() && crate::claude::waited_for(&error, &mut waited).await {
                        continue;
                    }
                    let Some(setting) = refused_setting(&body, &error) else {
                        return Err(error);
                    };
                    leave_out(&mut body, setting);
                    let mut known = REFUSED.lock().unwrap_or_else(PoisonError::into_inner);
                    known.insert((key.clone(), setting));
                }
            }
        }
    }

    async fn answer_of(&self, response: reqwest::Response) -> Result<Value> {
        let body: Value = read_json(response, "the OpenAI-compatible provider returned an invalid response").await?;
        if let Some(message) = error_message(&body) {
            tracing::warn!(detail = %message, "the OpenAI-compatible provider could not complete the request");
            bail!("The OpenAI-compatible provider could not complete the request. The server log has the provider's message.")
        }
        Ok(body)
    }
}

/// The endpoint and the model that rank passages at a provider that has them (V0.13.65).
/// shortcut: one model per provider, a setting when someone wants another.
pub(crate) fn reranker(base_url: &str) -> Option<(&'static str, &'static str)> {
    let known = [
        (
            "https://api.cohere.",
            "https://api.cohere.com/v2/rerank",
            "rerank-v5.0-pro",
        ),
        ("https://api.voyageai.com/", "/rerank", "rerank-3"),
        ("https://api.jina.ai/", "/rerank", "jina-reranker-v3.5"),
    ];
    let found = known.into_iter().find(|(host, ..)| base_url.starts_with(host))?;
    Some((found.1, found.2))
}

/// The passages of a ranking, best first. Voyage calls the list `data`, the others `results`.
fn ranking(body: &Value, count: usize) -> Result<Vec<usize>> {
    let rows = body["results"].as_array().or_else(|| body["data"].as_array());
    let mut rows = rows
        .context("the provider returned no ranking")?
        .iter()
        .filter_map(|row| Some((row["index"].as_u64()? as usize, row["relevance_score"].as_f64()?)))
        .filter(|(index, _)| *index < count)
        .collect::<Vec<_>>();
    if rows.is_empty() {
        bail!("the provider returned an empty ranking")
    }
    rows.sort_by(|one, other| other.1.total_cmp(&one.1));
    Ok(rows.into_iter().map(|(index, _)| index).collect())
}

/// Where vectors are asked for and with what, with the length the model's name asks for.
fn embedding_request(base_url: &str, model: &str, texts: Vec<String>, is_query: bool) -> (&'static str, Value) {
    let (model, length) = crate::vector_length(model);
    let (path, mut body) = embedding_form(base_url, model, texts, is_query);
    if let Some(length) = length {
        let own = ["https://api.voyageai.com/", "https://api.cohere."];
        let field = match own.iter().any(|host| base_url.starts_with(host)) {
            true => "output_dimension",
            false => "dimensions",
        };
        body[field] = json!(length);
    }
    (path, body)
}

/// A question and a passage each in the form the provider has for it (V0.13.63).
fn embedding_form(base_url: &str, model: &str, texts: Vec<String>, is_query: bool) -> (&'static str, Value) {
    let form = |query: &'static str, passage: &'static str| if is_query { query } else { passage };
    if base_url.starts_with("https://api.voyageai.com/") {
        let form = form("query", "document");
        return (
            "/embeddings",
            json!({ "model": model, "input": texts, "input_type": form }),
        );
    }
    if base_url.starts_with("https://api.jina.ai/") {
        let form = form("retrieval.query", "retrieval.passage");
        return (
            "/embeddings",
            json!({ "model": model, "input": texts, "task": form, "truncate": true }),
        );
    }
    // Cohere's OpenAI-compatible address knows no form; its own does.
    if base_url.starts_with("https://api.cohere.") {
        let form = form("search_query", "search_document");
        return (
            "https://api.cohere.com/v2/embed",
            json!({ "model": model, "texts": texts, "input_type": form, "embedding_types": ["float"] }),
        );
    }
    let is_gemini = base_url.starts_with("https://generativelanguage.googleapis.com/");
    let texts = match is_gemini && model.contains("gemini-embedding-2") {
        true => {
            let form = form("task: search result | query: ", "title: none | text: ");
            texts.iter().map(|text| format!("{form}{text}")).collect()
        }
        false => texts,
    };
    ("/embeddings", json!({ "model": model, "input": texts }))
}

/// One vector per input row, in the order of the rows' `index`. Cohere's own answer is a plain list, already in order.
pub(crate) fn parse_embeddings(body: &Value) -> Result<Vec<Vec<f32>>> {
    if let Some(rows) = body["embeddings"].get("float") {
        return serde_json::from_value(rows.clone()).context("the provider returned invalid embeddings");
    }
    let mut rows = body["data"]
        .as_array()
        .context("the provider returned no embeddings")?
        .iter()
        .map(|row| {
            let index = row["index"].as_u64().unwrap_or(0) as usize;
            let vector = row["embedding"]
                .as_array()
                .map(|values| {
                    values
                        .iter()
                        .filter_map(Value::as_f64)
                        .map(|value| value as f32)
                        .collect()
                })
                .unwrap_or_default();
            (index, vector)
        })
        .collect::<Vec<(usize, Vec<f32>)>>();
    rows.sort_by_key(|(index, _)| *index);
    Ok(rows.into_iter().map(|(_, vector)| vector).collect())
}

/// The model's window when the server lists one.
pub(crate) fn context_length(models: &Value, model: &str) -> Option<u32> {
    let entries = models["data"].as_array()?;
    entry_context(
        entries
            .iter()
            .find(|entry| entry["id"].as_str().is_some_and(|id| is_model(id, model)))?,
    )
}

/// The window of an entry of a model list: OpenAI-style lists rarely have it, vLLM calls it `max_model_len`, Claude
/// `max_input_tokens`, others `context_length` or `context_window`.
pub(crate) fn entry_context(entry: &Value) -> Option<u32> {
    [
        "context_length",
        "max_model_len",
        "context_window",
        "max_context_length",
        "max_input_tokens",
    ]
    .iter()
    .find_map(|key| entry[*key].as_u64())
    .map(|tokens| tokens.min(u64::from(u32::MAX)) as u32)
}

impl AiProvider for OpenAiCompatibleProvider {
    async fn chat(&self, request: ChatRequest) -> Result<ChatResponse> {
        if gpt::is_gpt(&self.base_url) {
            let body = gpt::body_of(&self.model, &request);
            let answer = self.respond(body.clone(), "OpenAI rejected the request").await?;
            let response = ChatResponse {
                written: gpt::written(&body, &answer),
                ..gpt::response_of(&answer)
            };
            return with_ending(response, gpt::ending(&answer), !request.tools.is_empty());
        }
        let body = self
            .completion(
                openrouter_chat_body(&self.model, &request),
                "The OpenAI-compatible provider rejected the request",
            )
            .await?;
        let response = openrouter_chat_response(&self.model, &body);
        with_ending(response, openai_ending(&body), !request.tools.is_empty())
    }

    async fn generate(&self, request: GenerateRequest) -> Result<String> {
        let answer = self.chat(request.to_chat()).await?.content;
        if answer.is_empty() {
            bail!("The OpenAI-compatible provider returned an empty answer")
        }
        Ok(answer)
    }

    async fn context_tokens(&self) -> Result<Option<u32>> {
        let response = self
            .request(reqwest::Method::GET, models_path(&self.base_url))
            .send()
            .await
            .context("could not reach the OpenAI-compatible provider")?;
        let models: Value = read_json(
            checked(response, "The OpenAI-compatible provider could not list its models").await?,
            "The OpenAI-compatible provider returned an invalid model list",
        )
        .await?;
        Ok(context_length(&models, &self.model))
    }

    async fn embed(&self, texts: Vec<String>, options: Value) -> Result<Vec<Vec<f32>>> {
        let model = self.settings.embedding_model.as_deref().unwrap_or(&self.model);
        let count = texts.len();
        let (path, body) = embedding_request(&self.base_url, model, texts, options["query"] == true);
        let response = self
            .post(path, body, "The OpenAI-compatible provider could not build embeddings")
            .await?;
        let body: Value = read_json(response, "The OpenAI-compatible provider returned invalid embeddings").await?;
        if let Some(message) = error_message(&body) {
            tracing::warn!(detail = %message, "the OpenAI-compatible provider could not build embeddings");
            bail!(
                "The OpenAI-compatible provider could not build embeddings. The server log has the provider's message."
            )
        }
        ensure_embeddings(parse_embeddings(&body)?, count)
    }

    async fn summarize(&self, target: String, options: Value) -> Result<String> {
        self.generate(GenerateRequest {
            system: None,
            prompt: "Write a concise factual summary using only the supplied content.".to_owned(),
            context: target,
            options,
        })
        .await
    }

    async fn rerank(&self, query: String, candidates: Vec<String>) -> Result<Vec<usize>> {
        let Some((path, model)) = reranker(&self.base_url) else {
            return llm_rerank(self, &query, &candidates).await;
        };
        let body = json!({ "model": model, "query": query, "documents": candidates });
        let response = self
            .post(path, body, "The provider could not rank the passages")
            .await?;
        let body: Value = read_json(response, "the provider returned an invalid ranking").await?;
        ranking(&body, candidates.len())
    }

    async fn analyze_image(&self, request: ImageAnalysisRequest) -> Result<String> {
        let (is_pdf, size) = (request.mime_type == crate::PDF, request.image_bytes.len());
        let image_url = format!(
            "data:{};base64,{}",
            request.mime_type,
            STANDARD.encode(request.image_bytes)
        );
        if gpt::is_gpt(&self.base_url) {
            if let Some(why) = gpt::refused_picture(&request.mime_type, size) {
                bail!("{why}")
            }
            let file = if is_pdf {
                json!({ "type": "input_file", "filename": "scan.pdf", "file_data": image_url })
            } else {
                json!({ "type": "input_image", "image_url": image_url })
            };
            let content = json!([{ "type": "input_text", "text": request.prompt }, file]);
            let mut body = gpt::asking(&self.model, json!([{ "role": "user", "content": content }]));
            body["instructions"] = json!("Describe repository images faithfully. Do not invent details.");
            let answer = self
                .respond(
                    body,
                    "OpenAI could not analyze this image; choose a model that reads pictures",
                )
                .await?;
            let answer = gpt::response_of(&answer).content;
            if answer.is_empty() {
                bail!("OpenAI returned an empty image description")
            }
            return Ok(answer);
        }
        let body = self
            .completion(
                json!({
                    "model": self.model,
                    "messages": [
                      { "role": "system", "content": "Describe repository images faithfully. Do not invent details." },
                      { "role": "user", "content": [
                        { "type": "text", "text": request.prompt },
                        { "type": "image_url", "image_url": { "url": image_url } }
                      ] }
                    ],
                    "temperature": 0.1,
                }),
                "The configured model could not analyze this image; choose a vision-capable model",
            )
            .await?;
        let answer = openrouter_chat_response(&self.model, &body).content;
        if answer.is_empty() {
            bail!("The OpenAI-compatible provider returned an empty image description")
        }
        Ok(answer)
    }

    /// Checks the key and the model id where the server lists models, then a tiny completion,
    /// because a model list can answer when every real request would fail.
    async fn test_connection(&self) -> Result<ProviderTestResult> {
        let result = |success: bool, message: String| ProviderTestResult {
            provider_id: self.settings.id.clone(),
            success,
            message,
        };
        let listed = match self
            .request(reqwest::Method::GET, models_path(&self.base_url))
            .send()
            .await
        {
            Ok(response) => response,
            Err(error) => return Ok(unreachable_result(&self.settings.id, &error)),
        };
        if matches!(listed.status().as_u16(), 401 | 403) {
            return Ok(result(
                false,
                "The provider rejected the API key. Enter a valid key and save the provider again.".to_owned(),
            ));
        }
        // A model released today may not be listed yet, so the list only explains a refusal (V0.13.10).
        let unlisted = match listed.status().is_success() {
            true => read_json::<Value>(listed, "invalid model list")
                .await
                .ok()
                .and_then(|models| {
                    let ids = models["data"]
                        .as_array()?
                        .iter()
                        .filter_map(|entry| entry["id"].as_str());
                    let ids = ids.collect::<Vec<_>>();
                    let missing = !ids.is_empty() && !ids.iter().any(|id| is_model(id, &self.model));
                    missing.then(|| {
                        format!(
                            "It lists {} model(s), for example '{}', and not this one.",
                            ids.len(),
                            ids[0]
                        )
                    })
                }),
            false => None,
        };
        let probe = if gpt::is_gpt(&self.base_url) {
            let body = gpt::asking(&self.model, json!("Reply with OK."));
            self.respond(body, "OpenAI rejected a test request").await
        } else {
            self.completion(
                json!({
                    "model": self.model,
                    "messages": [{ "role": "user", "content": "Reply with OK." }],
                    "max_tokens": 16,
                }),
                "The provider rejected a test request",
            )
            .await
        };
        if let Err(error) = probe {
            let unlisted = unlisted.unwrap_or_default();
            return Ok(result(false, format!("{error} {unlisted}").trim_end().to_owned()));
        }
        let leaves = if is_cloud_endpoint(&self.settings.provider_type, self.settings.base_url.as_deref()) {
            " Workspace content will leave this device only when you request an AI action."
        } else {
            ""
        };
        Ok(result(
            true,
            match unlisted {
                Some(_) => format!(
                    "The provider is ready with {}, which it does not list.{leaves}",
                    self.model
                ),
                None => format!("The provider is ready with {}.{leaves}", self.model),
            },
        ))
    }
}

#[cfg(test)]
mod tests {
    use super::{context_length, leave_out, parse_embeddings, refused_setting, OpenAiCompatibleProvider};
    use crate::{AiProvider, ChatMessage, ChatRequest, ChatRole, ProviderHttpError};
    use repomemo_domain::ProviderSettings;
    use serde_json::json;

    fn refusal(status: u16, detail: &str) -> anyhow::Error {
        anyhow::Error::new(ProviderHttpError {
            detail: detail.to_owned(),
            ..ProviderHttpError::new(status, "refused".to_owned())
        })
    }

    #[test]
    fn only_a_setting_the_refusal_names_is_left_out() {
        let mut body = json!({ "model": "m", "temperature": 0.2, "max_tokens": 16 });
        let limit = refusal(
            400,
            "Unsupported parameter: 'max_tokens'. Use 'max_completion_tokens' instead.",
        );
        assert_eq!(refused_setting(&body, &limit), Some("max_tokens"));
        leave_out(&mut body, "max_tokens");
        assert_eq!(
            body,
            json!({ "model": "m", "temperature": 0.2, "max_completion_tokens": 2048 })
        );
        assert_eq!(refused_setting(&body, &limit), None, "it is asked once");
        assert_eq!(
            refused_setting(&body, &refusal(400, "invalid temperature")),
            Some("temperature")
        );
        assert_eq!(refused_setting(&body, &refusal(400, "the prompt is too long")), None);
        let effort = json!({ "reasoning": { "effort": "low" } });
        let refused = refusal(
            400,
            "Unsupported parameter: 'reasoning.effort' is not supported with this model.",
        );
        assert_eq!(refused_setting(&effort, &refused), Some("reasoning"));
        let step = json!({ "reasoning_effort": "low", "response_format": {} });
        let named = |words: &str| refused_setting(&step, &refusal(400, words));
        assert_eq!(
            named("Thinking level is not supported for this model."),
            Some("reasoning_effort")
        );
        assert_eq!(named("json_schema is not supported"), Some("response_format"));
        assert_eq!(refused_setting(&body, &refusal(500, "temperature sensor failed")), None);
        assert!(
            !limit.to_string().contains("Unsupported"),
            "the provider's words are not shown"
        );
    }

    /// A server that refuses a temperature, as current Claude models do, and counts what it is asked.
    #[tokio::test]
    async fn a_model_that_refuses_a_temperature_answers_and_is_not_asked_twice_again() {
        use tokio::io::{AsyncReadExt, AsyncWriteExt};
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let port = listener.local_addr().unwrap().port();
        let server = tokio::spawn(async move {
            let mut statuses = Vec::new();
            while statuses.len() < 3 {
                let (mut stream, _) = listener.accept().await.unwrap();
                let mut asked = Vec::new();
                let mut buffer = [0u8; 4096];
                while !asked.ends_with(b"}") {
                    let read = stream.read(&mut buffer).await.unwrap();
                    asked.extend_from_slice(&buffer[..read]);
                }
                let refused = String::from_utf8_lossy(&asked).contains("temperature");
                let (status, body) = if refused {
                    (
                        "400 Bad Request",
                        r#"{"error":{"message":"temperature is not supported"}}"#,
                    )
                } else {
                    ("200 OK", r#"{"choices":[{"message":{"content":"Yes."}}]}"#)
                };
                statuses.push(&status[..3]);
                let length = body.len();
                let answer =
                    format!("HTTP/1.1 {status}\r\ncontent-length: {length}\r\nconnection: close\r\n\r\n{body}");
                stream.write_all(answer.as_bytes()).await.unwrap();
            }
            statuses
        });
        let provider = OpenAiCompatibleProvider::from_settings(ProviderSettings {
            id: "p".to_owned(),
            workspace_id: None,
            provider_type: "openai_compatible".to_owned(),
            name: "Test".to_owned(),
            base_url: Some(format!("http://127.0.0.1:{port}/v1")),
            model: Some("m".to_owned()),
            embedding_model: None,
            enabled: true,
            metadata: json!({}),
            api_key: None,
        })
        .unwrap();
        let ask = || ChatRequest {
            messages: vec![ChatMessage::new(ChatRole::User, "Ready?")],
            tools: Vec::new(),
            options: json!({}),
        };
        assert_eq!(provider.chat(ask()).await.unwrap().content, "Yes.");
        assert_eq!(provider.chat(ask()).await.unwrap().content, "Yes.");
        assert_eq!(server.await.unwrap(), ["400", "200", "200"]);
    }

    #[test]
    fn a_question_and_a_passage_are_embedded_each_in_its_form() {
        let ask =
            |base: &str, model: &str, query: bool| super::embedding_request(base, model, vec!["x".to_owned()], query);
        let voyage = "https://api.voyageai.com/v1";
        assert_eq!(ask(voyage, "voyage-4", true).1["input_type"], "query");
        assert_eq!(ask(voyage, "voyage-4", false).1["input_type"], "document");
        assert_eq!(
            ask("https://api.jina.ai/v1", "jina-embeddings-v3", true).1["task"],
            "retrieval.query"
        );
        let (path, body) = ask("https://api.cohere.ai/compatibility/v1", "embed-v5.0-fast", false);
        assert_eq!(
            (path, &body["input_type"]),
            ("https://api.cohere.com/v2/embed", &json!("search_document"))
        );
        let gemini = "https://generativelanguage.googleapis.com/v1beta/openai";
        assert_eq!(
            ask(gemini, "gemini-embedding-2", true).1["input"][0],
            "task: search result | query: x"
        );
        assert_eq!(ask(gemini, "gemini-embedding-001", true).1["input"][0], "x");
        let plain = ask("https://api.openai.com/v1", "text-embedding-3-small", true);
        assert_eq!(plain.1, json!({ "model": "text-embedding-3-small", "input": ["x"] }));
        let short = ask("https://api.openai.com/v1", "text-embedding-3-small@512", true).1;
        assert_eq!(
            (&short["model"], &short["dimensions"]),
            (&json!("text-embedding-3-small"), &json!(512))
        );
        assert_eq!(ask(voyage, "voyage-4@256", true).1["output_dimension"], 256);
        let cohere = json!({ "embeddings": { "float": [[0.5, 1.0]] } });
        assert_eq!(parse_embeddings(&cohere).unwrap(), vec![vec![0.5, 1.0]]);
    }

    #[test]
    fn a_ranking_is_read_from_every_provider_that_has_one() {
        let rows = json!([{ "index": 0, "relevance_score": 0.2 }, { "index": 2, "relevance_score": 0.9 }, { "index": 9, "relevance_score": 1.0 }]);
        assert_eq!(super::ranking(&json!({ "results": rows }), 3).unwrap(), [2, 0]);
        assert_eq!(super::ranking(&json!({ "data": rows }), 3).unwrap(), [2, 0]);
        assert!(super::ranking(&json!({}), 3).is_err());
        assert!(super::reranker("https://api.voyageai.com/v1").is_some());
        assert!(super::reranker("https://api.openai.com/v1").is_none());
    }

    #[test]
    fn embeddings_come_back_in_input_order() {
        let body = json!({ "data": [
            { "index": 1, "embedding": [0.3, 0.4] },
            { "index": 0, "embedding": [0.1, 0.2] }
        ] });
        let vectors = parse_embeddings(&body).unwrap();
        assert_eq!(vectors, vec![vec![0.1, 0.2], vec![0.3, 0.4]]);
        assert!(parse_embeddings(&json!({})).is_err());
    }

    #[test]
    fn the_context_window_is_read_under_the_names_servers_use() {
        let models = json!({ "data": [
            { "id": "vllm-model", "max_model_len": 32768 },
            { "id": "other", "context_length": 16000 },
            { "id": "plain" }
        ] });
        assert_eq!(context_length(&models, "vllm-model"), Some(32_768));
        assert_eq!(context_length(&models, "other"), Some(16_000));
        assert_eq!(context_length(&models, "plain"), None);
        assert_eq!(context_length(&models, "missing"), None);
    }
}
