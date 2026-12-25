//! Claude through its own API, the Messages API (V0.13.13), in place of the OpenAI-compatible address Anthropic offers for testing. A
//! connection to `api.anthropic.com` uses it without a change; its client, its address checks and its error messages are the ones
//! every provider has.

use std::{
    collections::HashMap,
    sync::{Mutex, PoisonError},
    time::Duration,
};

use anyhow::{bail, Context, Result};
use base64::{engine::general_purpose::STANDARD, Engine};
use repomemo_domain::{ProviderSettings, ProviderTestResult};
use serde_json::{json, Value};

use crate::{
    checked, llm_rerank, openai, provider_client, read_json, unreachable_result, validate_settings, AiProvider,
    ChatMessage, ChatRequest, ChatResponse, ChatRole, GenerateRequest, ImageAnalysisRequest, ProviderHttpError,
    ToolCall, Usage, Written,
};

/// The host whose connections speak the Messages API.
const HOST: &str = "https://api.anthropic.com/";
/// The version of the API the bodies here are written for. It refuses a temperature for every model, so none is sent.
const VERSION: &str = "2026-10-21";
/// The most a reply may take, reasoning included. The API needs a number; a reply over it is cut off.
const MAX_TOKENS: u32 = 16_000;

/// What each model can do, as the API describes it, asked once while the server runs.
static MODELS: Mutex<Option<HashMap<String, Value>>> = Mutex::new(None);

/// Claude run for Google Cloud, which speaks the same API at addresses of its own.
const GOOGLE_HOST: &str = "https://claude.googleapis.com/";

/// Whether a connection at this address speaks the Messages API: Claude's own address, Google Cloud's, or a path `/anthropic`, which is where
/// Azure, Amazon Bedrock and gateways offer it (V0.13.49).
pub(crate) fn is_claude(base_url: &str) -> bool {
    let address = base_url.trim();
    let path = address.split_once("://").and_then(|(_, rest)| rest.split_once('/'));
    address.starts_with(HOST)
        || address.starts_with(GOOGLE_HOST)
        || path.is_some_and(|(_, path)| path.split('/').any(|part| part == "anthropic"))
}

/// The key as Claude's API takes it, which is not as a bearer token. One made for a whole organization needs its workspace named.
pub(crate) fn with_key(
    request: reqwest::RequestBuilder,
    key: Option<&str>,
    workspace: Option<&str>,
) -> reqwest::RequestBuilder {
    let mut request = request.header("anthropic-version", VERSION);
    if let Some(workspace) = workspace {
        request = request.header("anthropic-workspace-id", workspace);
    }
    match key {
        Some(key) => {
            let key = &crate::current_key(key).unwrap_or_default();
            match crate::key_headers(key) {
                Some(headers) => crate::with_headers(request, headers),
                None if crate::is_token(key) => request.bearer_auth(key),
                None => request.header("x-api-key", key),
            }
        }
        None => request,
    }
}

/// The largest picture the API takes, as it is sent: base64, a third longer than the file.
const PICTURE_BYTES: usize = 10_000_000;

/// Why a picture cannot be sent, said before it is. A picture with too many pixels is made smaller by the API itself.
fn refused_picture(mime_type: &str, bytes: usize) -> Option<String> {
    if mime_type == crate::PDF {
        return (bytes > crate::PDF_BYTES).then(|| crate::PDF_TOO_LARGE.to_owned());
    }
    if !["image/jpeg", "image/png", "image/gif", "image/webp"].contains(&mime_type) {
        return Some(format!(
            "Claude reads JPEG, PNG, GIF and WebP pictures, and this one is {mime_type}."
        ));
    }
    (bytes.div_ceil(3) * 4 > PICTURE_BYTES)
        .then(|| "This picture is larger than the 7 MB Claude takes. Save it smaller and upload it again.".to_owned())
}

#[derive(Debug, Clone)]
pub struct ClaudeProvider {
    settings: ProviderSettings,
    client: reqwest::Client,
    base_url: String,
    model: String,
    api_key: Option<String>,
}

impl ClaudeProvider {
    pub fn from_settings(settings: ProviderSettings) -> Result<Self> {
        validate_settings(&settings)?;
        let cloud = crate::is_cloud_endpoint(&settings.provider_type, settings.base_url.as_deref());
        crate::current_key(settings.api_key.as_deref().unwrap_or_default().trim())?;
        let text = |value: &Option<String>| value.as_deref().unwrap_or_default().trim().to_owned();
        Ok(Self {
            base_url: text(&settings.base_url).trim_end_matches('/').to_owned(),
            model: text(&settings.model),
            api_key: Some(text(&settings.api_key)).filter(|key| !key.is_empty()),
            // A model that reasons first takes longer than one that does not.
            client: provider_client(Duration::from_secs(300), cloud).context("failed to configure the AI client")?,
            settings,
        })
    }

    fn request(&self, method: reqwest::Method, path: &str) -> reqwest::RequestBuilder {
        let request = self.client.request(method, format!("{}{path}", self.base_url));
        with_key(
            request,
            self.api_key.as_deref(),
            self.settings.metadata["key_workspace"].as_str(),
        )
    }

    /// The model as the API describes it; null when it could not be asked, and then nothing optional is sent.
    async fn described(&self) -> Value {
        let known = |models: &Option<HashMap<String, Value>>| models.as_ref()?.get(&self.model).cloned();
        if let Some(model) = known(&MODELS.lock().unwrap_or_else(PoisonError::into_inner)) {
            return model;
        }
        let answer = self
            .request(reqwest::Method::GET, &format!("/models/{}", self.model))
            .send()
            .await;
        let Ok(response) = answer.and_then(reqwest::Response::error_for_status) else {
            return Value::Null;
        };
        let Ok(model) = read_json::<Value>(response, "Claude described the model in an unknown way").await else {
            return Value::Null;
        };
        let mut known = MODELS.lock().unwrap_or_else(PoisonError::into_inner);
        known.get_or_insert_default().insert(self.model.clone(), model.clone());
        model
    }

    /// Has a prompt that may not leave room for its answer counted by the API, free of charge, and shortens the answer to what is left.
    async fn make_room(&self, body: &mut Value) -> Result<()> {
        // Three bytes make a token or less in every script, so most prompts need no count.
        let most = body.to_string().len() as u64 / 3;
        if most < COUNT_FROM {
            return Ok(());
        }
        let Some(window) = self.described().await["max_input_tokens"].as_u64() else {
            return Ok(());
        };
        if most + u64::from(MAX_TOKENS) < window {
            return Ok(());
        }
        let asked = body["max_tokens"].as_u64().unwrap_or_default();
        let mut counted = body.clone();
        if let Some(fields) = counted.as_object_mut() {
            fields.retain(|name, _| ["model", "messages", "system", "tools"].contains(&name.as_str()));
        }
        let request = self
            .request(reqwest::Method::POST, "/messages/count_tokens")
            .json(&counted);
        let response = request.send().await.context("could not reach Claude")?;
        let response = checked(response, "Claude could not count the request").await?;
        let count: Value = read_json(response, "Claude returned an invalid count").await?;
        body["max_tokens"] = json!(room(count["input_tokens"].as_u64().unwrap_or_default(), window)?.min(asked));
        Ok(())
    }

    /// Asks, and asks again when Claude is busy, after the time it names.
    async fn message(&self, body: &Value, action: &str) -> Result<Value> {
        let mut body = body.clone();
        body["stream"] = json!(true);
        let mut waited = 0;
        loop {
            let error = match self.streamed(&body, action).await {
                Err(error) => error,
                whole => return whole,
            };
            let Some(wait) = error
                .downcast_ref::<ProviderHttpError>()
                .and_then(|error| pause(error, waited))
            else {
                return Err(error);
            };
            tracing::info!(seconds = wait, "Claude is busy; asking again after a pause");
            tokio::time::sleep(Duration::from_secs(wait)).await;
            waited += wait;
        }
    }

    async fn streamed(&self, body: &Value, action: &str) -> Result<Value> {
        let request = self.request(reqwest::Method::POST, "/messages").json(body);
        let response = request.send().await.context("could not reach Claude")?;
        let mut response = checked(response, action).await?;
        let mut reply = Reply::default();
        let mut taken = 0;
        while let Some(chunk) = response.chunk().await.context("the connection to Claude broke off")? {
            taken += chunk.len();
            if taken > crate::MAX_RESPONSE_BYTES {
                bail!("Claude's reply is too large")
            }
            reply.read(&chunk)?;
        }
        reply.whole()
    }
}

/// No model has a window so small that a prompt under this needs a count.
const COUNT_FROM: u64 = 100_000;
/// An answer shorter than this is not worth asking for.
const LEAST_TOKENS: u64 = 2_000;

/// How long the answer may be after a prompt of `count` tokens.
fn room(count: u64, window: u64) -> Result<u64> {
    let left = window.saturating_sub(count);
    if left < LEAST_TOKENS {
        bail!("This is {count} tokens, and the model reads {window} with its answer. Ask about fewer or shorter files.")
    }
    Ok(left.min(u64::from(MAX_TOKENS)))
}

/// The longest a request waits for a busy provider, all its pauses together; after that the fallback model answers, or the person
/// is told how long to wait.
const LONGEST_WAIT: u64 = 60;

/// How long to wait before asking again, or `None` when that would not help: a spent budget is also a 429, and names no time.
pub(crate) fn pause(error: &ProviderHttpError, waited: u64) -> Option<u64> {
    let wait = match (error.status, error.wait) {
        (429 | 503 | 529, Some(seconds)) => seconds.max(1),
        (503 | 529, None) => (waited * 2).max(2),
        _ => return None,
    };
    (waited + wait <= LONGEST_WAIT).then_some(wait)
}

/// Waits when that would help and says whether the request is to be made again; `waited` counts the seconds so far.
pub(crate) async fn waited_for(error: &anyhow::Error, waited: &mut u64) -> bool {
    let busy = error.downcast_ref::<ProviderHttpError>();
    let Some(wait) = busy.and_then(|busy| pause(busy, *waited)) else {
        return false;
    };
    tracing::info!(seconds = wait, "The provider is busy; asking again after a pause");
    tokio::time::sleep(Duration::from_secs(wait)).await;
    *waited += wait;
    true
}

/// A reply put together from the parts it arrives in (V0.13.22). A long one would otherwise leave the connection silent for minutes,
/// and some networks cut that.
/// shortcut: the words are shown when the reply is whole; pass each part on when the chat itself streams.
#[derive(Default)]
struct Reply {
    /// What has arrived of a line that is not whole.
    line: Vec<u8>,
    message: Value,
    /// The arguments of the call that is arriving, which come as pieces of JSON.
    arguments: String,
    ended: bool,
}

impl Reply {
    fn read(&mut self, chunk: &[u8]) -> Result<()> {
        for byte in chunk {
            if *byte != b'\n' {
                self.line.push(*byte);
                continue;
            }
            let line = std::mem::take(&mut self.line);
            if let Some(data) = line.strip_prefix(b"data:") {
                self.event(&serde_json::from_slice(data).context("Claude returned an invalid response")?)?;
            }
        }
        Ok(())
    }

    fn event(&mut self, event: &Value) -> Result<()> {
        let index = event["index"].as_u64().unwrap_or_default() as usize;
        match event["type"].as_str().unwrap_or_default() {
            "message_start" => self.message = event["message"].clone(),
            "content_block_start" => {
                self.arguments.clear();
                if let Some(content) = self.message["content"].as_array_mut() {
                    content.push(event["content_block"].clone());
                }
            }
            "content_block_delta" => {
                let delta = &event["delta"];
                if let Some(part) = delta["partial_json"].as_str() {
                    self.arguments.push_str(part);
                }
                for name in ["text", "thinking", "signature"] {
                    let (Some(part), Some(block)) = (delta[name].as_str(), self.message["content"].get_mut(index))
                    else {
                        continue;
                    };
                    let so_far = block[name].as_str().unwrap_or_default();
                    block[name] = json!(format!("{so_far}{part}"));
                }
            }
            "content_block_stop" if !self.arguments.is_empty() => {
                // A call that was cut off is not JSON; its reply does not end with `tool_use`, so it is never run.
                let input = serde_json::from_str(&self.arguments).unwrap_or_else(|_| json!({}));
                if let Some(block) = self.message["content"].get_mut(index) {
                    block["input"] = input;
                }
                self.arguments.clear();
            }
            "message_delta" => {
                self.message["stop_reason"] = event["delta"]["stop_reason"].clone();
                // The counts are totals so far, so the last one holds.
                for (name, count) in event["usage"].as_object().into_iter().flatten() {
                    self.message["usage"][name] = count.clone();
                }
            }
            "message_stop" => self.ended = true,
            "error" => {
                tracing::warn!(detail = %event["error"]["message"], "Claude broke off a reply");
                let status = if event["error"]["type"] == "overloaded_error" {
                    529
                } else {
                    500
                };
                let message = "Claude broke off its reply. Try again shortly.".to_owned();
                return Err(ProviderHttpError::new(status, message).into());
            }
            _ => {}
        }
        Ok(())
    }

    fn whole(self) -> Result<Value> {
        if !self.ended {
            bail!("the connection to Claude broke off before its reply was whole")
        }
        Ok(self.message)
    }
}

/// The conversation in the API's shape: the system text apart, a call and its result as blocks, and all the results of a turn in one
/// message, since the model stops asking for several at once when they come apart.
///
/// Claude wants its reasoning back with the calls it led to, unchanged, and refuses it after a text that is not the one it answered.
/// So a turn goes back as it was written while all before it is the same, and as plain text and calls otherwise.
fn body_of(model: &str, request: &ChatRequest) -> Value {
    let tools = request
        .tools
        .iter()
        .map(|tool| json!({ "name": tool.name, "description": tool.description, "input_schema": tool.parameters }));
    let tools: Value = tools.collect();
    let mut system = String::new();
    let mut messages: Vec<Value> = Vec::new();
    for message in &request.messages {
        let (role, blocks) = match message.role {
            ChatRole::System => {
                if !system.is_empty() {
                    system.push_str("\n\n");
                }
                system.push_str(&message.content);
                continue;
            }
            ChatRole::Assistant => {
                let before = digest(model, &system, &tools, &messages);
                let written = message.written.as_ref().filter(|written| written.after == before);
                let blocks = written.map_or_else(|| assistant_blocks(message), |written| written.blocks.clone());
                ("assistant", blocks)
            }
            ChatRole::Tool => ("user", vec![result_block(message)]),
            ChatRole::User => ("user", text_block(&message.content)),
        };
        if blocks.is_empty() {
            continue;
        }
        let last = messages.last_mut().filter(|last| last["role"] == role);
        match last.and_then(|last| last["content"].as_array_mut()) {
            Some(content) => content.extend(blocks),
            None => messages.push(json!({ "role": role, "content": blocks })),
        }
    }
    let mut body = json!({ "model": model, "max_tokens": MAX_TOKENS, "messages": messages });
    if !system.is_empty() {
        body["system"] = json!([{ "type": "text", "text": system }]);
    }
    if !request.tools.is_empty() {
        body["tools"] = tools;
        // A request with tools is followed by others that begin the same way: up to the end of the system text for the next question,
        // up to the last message for the next step. Any other request is made once, and keeping it would only cost more.
        body["cache_control"] = json!({ "type": "ephemeral" });
        if !system.is_empty() {
            body["system"][0]["cache_control"] = json!({ "type": "ephemeral" });
        }
    }
    body
}

const REFUSED: &str = "Claude declined to answer this. Ask it in another way, or choose another model.";
pub(crate) const CUT_OFF: &str =
    "The answer was cut off: it reached the longest reply the model may give. Ask for a part of it.";

enum Ending {
    Refused,
    CutOff,
}

/// How a reply ended, when it did not end because it was finished or called a tool.
fn ending(answer: &Value) -> Option<Ending> {
    match answer["stop_reason"].as_str()? {
        "refusal" => Some(Ending::Refused),
        "max_tokens" | "model_context_window_exceeded" => Some(Ending::CutOff),
        _ => None,
    }
}

/// What a turn answers: the model, the system text, the tools and every message before it.
pub(crate) fn digest(model: &str, system: &str, tools: &Value, messages: &[Value]) -> u64 {
    use std::hash::{DefaultHasher, Hash, Hasher};
    let mut hasher = DefaultHasher::new();
    (model, system, tools.to_string()).hash(&mut hasher);
    messages
        .iter()
        .for_each(|message| message.to_string().hash(&mut hasher));
    hasher.finish()
}

/// The turn to send back with the next request, when it holds reasoning; `body` is the request it answered.
fn written(body: &Value, answer: &Value) -> Option<Written> {
    let blocks = answer["content"].as_array()?;
    let reasons = |block: &Value| matches!(block["type"].as_str(), Some("thinking" | "redacted_thinking"));
    if answer["stop_reason"] != "tool_use" || !blocks.iter().any(reasons) {
        return None;
    }
    let system = body["system"][0]["text"].as_str().unwrap_or_default();
    let none = json!([]);
    let tools = body.get("tools").unwrap_or(&none);
    let after = digest(body["model"].as_str()?, system, tools, body["messages"].as_array()?);
    Some(Written {
        blocks: blocks.clone(),
        after,
    })
}

/// A model may give shorter replies than the usual limit; more than it has is refused.
fn longest(body: &mut Value, model: &Value) {
    if let Some(most) = model["max_tokens"]
        .as_u64()
        .filter(|most| *most < u64::from(MAX_TOKENS))
    {
        body["max_tokens"] = json!(most);
    }
}

/// Adds what a call asks for beside its text, where the model has it: a small step of CAIRN's own asks for little effort. An answer
/// to a person asks for none, so the model's own default holds. One that has to be JSON asks for its shape (V0.13.20).
fn fit(body: &mut Value, options: &Value, model: &Value) {
    let can = |what: &str| model.pointer(&format!("/capabilities/{what}/supported")) == Some(&Value::Bool(true));
    if let Some(effort) = options["effort"]
        .as_str()
        .filter(|effort| can(&format!("effort/{effort}")))
    {
        body["output_config"]["effort"] = json!(effort);
    }
    if options["shape"].is_object() && can("structured_outputs") {
        body["output_config"]["format"] = json!({ "type": "json_schema", "schema": options["shape"] });
    }
}

/// The API refuses an empty text.
fn text_block(text: &str) -> Vec<Value> {
    if text.trim().is_empty() {
        return Vec::new();
    }
    vec![json!({ "type": "text", "text": text })]
}

fn assistant_blocks(message: &ChatMessage) -> Vec<Value> {
    let mut blocks = text_block(&message.content);
    blocks.extend(message.tool_calls.iter().map(|call| {
        // A call whose arguments could not be read is kept as text; the API takes only an object.
        let input = if call.arguments.is_object() {
            call.arguments.clone()
        } else {
            json!({})
        };
        json!({ "type": "tool_use", "id": call.id, "name": call.name, "input": input })
    }));
    blocks
}

fn result_block(message: &ChatMessage) -> Value {
    json!({ "type": "tool_result", "tool_use_id": message.tool_call_id, "content": message.content })
}

/// A reply that was cut off can end inside a call, whose input is then only a part. None of its calls is run (V0.13.14).
fn response_of(body: &Value) -> ChatResponse {
    let whole = body["stop_reason"] == "tool_use";
    let mut response = ChatResponse::text("");
    for block in body["content"].as_array().into_iter().flatten() {
        match block["type"].as_str() {
            Some("text") => response.content.push_str(block["text"].as_str().unwrap_or_default()),
            Some("tool_use") if whole => response.tool_calls.push(ToolCall {
                id: block["id"].as_str().unwrap_or_default().to_owned(),
                name: block["name"].as_str().unwrap_or_default().to_owned(),
                arguments: block["input"].clone(),
            }),
            _ => {}
        }
    }
    response.content = response.content.trim().to_owned();
    response.usage = usage_of(&body["usage"]);
    response
}

/// What was read: the part that was reused and the part that was kept for later are apart from `input_tokens`, and all of it counts.
fn usage_of(usage: &Value) -> Option<Usage> {
    let count = |name: &str| usage[name].as_u64().unwrap_or_default().min(u64::from(u32::MAX)) as u32;
    let input = ["input_tokens", "cache_creation_input_tokens", "cache_read_input_tokens"];
    usage.is_object().then(|| Usage {
        input_tokens: input.into_iter().map(count).fold(0, u32::saturating_add),
        output_tokens: count("output_tokens"),
        cached_tokens: count("cache_read_input_tokens"),
    })
}

impl AiProvider for ClaudeProvider {
    async fn chat(&self, request: ChatRequest) -> Result<ChatResponse> {
        let mut body = body_of(&self.model, &request);
        if ["effort", "shape"]
            .iter()
            .any(|option| request.options.get(option).is_some())
        {
            fit(&mut body, &request.options, &self.described().await);
        }
        longest(&mut body, &self.described().await);
        self.make_room(&mut body).await?;
        let answer = self.message(&body, "Claude rejected the request").await?;
        if answer["stop_reason"] == "schema_enforcement_failed" {
            bail!("Claude did not keep to the shape that was asked for. Try again.")
        }
        let mut response = ChatResponse {
            written: written(&body, &answer),
            ..response_of(&answer)
        };
        match ending(&answer) {
            // A step of CAIRN's own gets no words in place of what it asked for.
            Some(Ending::Refused) if request.tools.is_empty() => bail!("{REFUSED}"),
            Some(Ending::Refused) => {
                tracing::info!(category = %answer["stop_details"]["category"], "Claude declined a request");
                response.content = REFUSED.to_owned();
            }
            Some(Ending::CutOff) if response.content.is_empty() => bail!("{CUT_OFF}"),
            Some(Ending::CutOff) if !request.tools.is_empty() => {
                response.content.push_str(&format!("\n\n*{CUT_OFF}*"));
            }
            _ => {}
        }
        Ok(response)
    }

    async fn generate(&self, request: GenerateRequest) -> Result<String> {
        let answer = self.chat(request.to_chat()).await?.content;
        if answer.is_empty() {
            bail!("Claude returned an empty answer")
        }
        Ok(answer)
    }

    async fn context_tokens(&self) -> Result<Option<u32>> {
        let window = self.described().await["max_input_tokens"].as_u64();
        Ok(window.and_then(|tokens| u32::try_from(tokens).ok()))
    }

    async fn embed(&self, _texts: Vec<String>, _options: Value) -> Result<Vec<Vec<f32>>> {
        bail!("Claude has no embedding models. Add another connection for them.")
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
        llm_rerank(self, &query, &candidates).await
    }

    async fn analyze_image(&self, request: ImageAnalysisRequest) -> Result<String> {
        if let Some(why) = refused_picture(&request.mime_type, request.image_bytes.len()) {
            bail!("{why}")
        }
        let kind = if request.mime_type == crate::PDF {
            "document"
        } else {
            "image"
        };
        let picture =
            json!({ "type": "base64", "media_type": request.mime_type, "data": STANDARD.encode(request.image_bytes) });
        let body = json!({
            "model": self.model,
            "max_tokens": MAX_TOKENS,
            "system": "Describe repository images faithfully. Do not invent details.",
            "messages": [{ "role": "user", "content": [
                { "type": kind, "source": picture },
                { "type": "text", "text": request.prompt },
            ] }],
        });
        let answer = response_of(&self.message(&body, "Claude could not analyze this image").await?).content;
        if answer.is_empty() {
            bail!("Claude returned an empty image description")
        }
        Ok(answer)
    }

    async fn test_connection(&self) -> Result<ProviderTestResult> {
        let result = |success: bool, message: String| ProviderTestResult {
            provider_id: self.settings.id.clone(),
            success,
            message,
        };
        // The list tells a wrong key from a wrong model.
        let request = self.request(reqwest::Method::GET, openai::models_path(&self.base_url));
        let listed = match request.send().await {
            Ok(response) => response,
            Err(error) => return Ok(unreachable_result(&self.settings.id, &error)),
        };
        if listed.status().as_u16() == 401 {
            let message = "Claude rejected the API key. Enter a valid key and save the connection again.";
            return Ok(result(false, message.to_owned()));
        }
        let ask = ChatRequest {
            messages: vec![ChatMessage::new(ChatRole::User, "Reply with OK.")],
            tools: Vec::new(),
            options: json!({}),
        };
        let leaves = "Workspace content will leave this device only when you request an AI action.";
        Ok(match self.chat(ask).await {
            Ok(_) => result(true, format!("The provider is ready with {}. {leaves}", self.model)),
            Err(error) => result(false, error.to_string()),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ToolSpec;

    fn call(id: &str) -> ToolCall {
        ToolCall {
            id: id.to_owned(),
            name: "read".to_owned(),
            arguments: json!({ "path": id }),
        }
    }

    fn asked(messages: Vec<ChatMessage>) -> ChatRequest {
        let read = ToolSpec {
            name: "read".to_owned(),
            description: "Reads a file.".to_owned(),
            parameters: json!({ "type": "object" }),
        };
        ChatRequest {
            messages,
            tools: vec![read],
            options: json!({ "temperature": 0.2 }),
        }
    }

    #[test]
    fn the_workspace_is_named_only_for_a_key_that_needs_it() {
        let sent = |workspace: Option<&str>| {
            let request = with_key(
                reqwest::Client::new().get("https://api.anthropic.com/v1/models"),
                Some("k"),
                workspace,
            );
            request
                .build()
                .unwrap()
                .headers()
                .get("anthropic-workspace-id")
                .cloned()
        };
        assert_eq!(sent(Some("wrkspc_1")).unwrap(), "wrkspc_1");
        assert!(sent(None).is_none());
    }

    #[test]
    fn a_chat_with_tools_is_sent_in_the_shape_of_the_messages_api() {
        let body = body_of(
            "claude-x",
            &asked(vec![
                ChatMessage::new(ChatRole::System, "Be brief."),
                ChatMessage::new(ChatRole::User, "What do a and b say?"),
                ChatMessage::assistant_calls("", vec![call("a"), call("b")]),
                ChatMessage::tool_result("a", "one"),
                ChatMessage::tool_result("b", "two"),
            ]),
        );
        assert_eq!(body["system"][0]["text"], "Be brief.");
        assert_eq!(body["system"][0]["cache_control"]["type"], "ephemeral");
        assert_eq!(body["tools"][0]["input_schema"]["type"], "object");
        assert!(body.get("temperature").is_none(), "the API refuses one");
        let messages = body["messages"].as_array().unwrap();
        assert_eq!(messages.len(), 3, "both results are in one message");
        assert_eq!(messages[1]["content"][1]["input"]["path"], "b");
        assert_eq!(
            messages[2]["content"][1],
            json!({ "type": "tool_result", "tool_use_id": "b", "content": "two" })
        );
    }

    #[test]
    fn an_answer_is_read_with_its_calls_and_all_it_read() {
        let response = response_of(&json!({
            "content": [
                { "type": "thinking", "thinking": "", "signature": "x" },
                { "type": "text", "text": "Let me look." },
                { "type": "tool_use", "id": "t1", "name": "read", "input": { "path": "a" } },
            ],
            "stop_reason": "tool_use",
            "usage": { "input_tokens": 10, "cache_read_input_tokens": 90, "output_tokens": 5 },
        }));
        assert_eq!(response.content, "Let me look.");
        assert_eq!(response.tool_calls[0].arguments["path"], "a");
        assert_eq!(
            response.usage,
            Some(Usage {
                input_tokens: 100,
                output_tokens: 5,
                cached_tokens: 90
            })
        );
    }

    #[test]
    fn a_call_that_was_cut_off_is_not_run() {
        let response = response_of(&json!({
            "content": [{ "type": "tool_use", "id": "t1", "name": "read", "input": {} }],
            "stop_reason": "max_tokens",
        }));
        assert!(response.tool_calls.is_empty());
    }

    #[test]
    fn reasoning_goes_back_unchanged_while_a_run_goes_on() {
        let mut messages = vec![ChatMessage::new(ChatRole::User, "What does a say?")];
        for step in ["a", "b", "c"] {
            let body = body_of("claude-x", &asked(messages.clone()));
            let blocks = json!([
                { "type": "thinking", "thinking": "", "signature": step },
                { "type": "tool_use", "id": step, "name": "read", "input": { "path": step } },
            ]);
            let answer = json!({ "stop_reason": "tool_use", "content": blocks });
            messages.push(ChatMessage {
                written: written(&body, &answer),
                ..ChatMessage::assistant_calls("", vec![call(step)])
            });
            messages.push(ChatMessage::tool_result(step, "found"));
        }
        let kept = |model: &str, messages: &[ChatMessage]| {
            body_of(model, &asked(messages.to_vec()))
                .to_string()
                .matches("signature")
                .count()
        };
        assert_eq!(kept("claude-x", &messages), 3);
        assert_eq!(kept("claude-y", &messages), 0, "another model does not read it");
        // CAIRN shortens the oldest result to make room: what was written after it would be refused, and is left out.
        messages[2].content = "[left out]".to_owned();
        assert_eq!(kept("claude-x", &messages), 1);
    }

    #[test]
    fn effort_is_asked_for_only_where_the_model_has_it() {
        let options = json!({ "effort": "low" });
        let model = json!({ "capabilities": { "effort": { "low": { "supported": true } } } });
        let mut body = json!({});
        fit(&mut body, &options, &model);
        assert_eq!(body, json!({ "output_config": { "effort": "low" } }));
        let mut body = json!({});
        fit(&mut body, &options, &Value::Null);
        assert_eq!(body, json!({}));
    }

    #[test]
    fn nothing_the_api_would_refuse_is_sent() {
        let options = json!({ "temperature": 0.2, "top_p": 0.9, "num_ctx": 8192, "effort": "low" });
        let request = ChatRequest {
            options,
            ..asked(vec![ChatMessage::new(ChatRole::User, "Hello")])
        };
        let body = body_of("claude-x", &request);
        let sent: Vec<&String> = body.as_object().unwrap().keys().collect();
        assert!(
            sent.iter()
                .all(|key| ["model", "max_tokens", "messages", "tools", "cache_control"].contains(&key.as_str())),
            "{sent:?}"
        );
    }

    #[test]
    fn a_shape_is_sent_as_a_schema() {
        let model = json!({ "capabilities": { "structured_outputs": { "supported": true } } });
        let mut body = json!({});
        fit(&mut body, &json!({ "shape": { "type": "object" } }), &model);
        let format = json!({ "type": "json_schema", "schema": { "type": "object" } });
        assert_eq!(body["output_config"]["format"], format);
    }

    #[test]
    fn a_picture_the_api_would_refuse_is_not_sent() {
        assert_eq!(refused_picture("image/png", 5_000_000), None);
        assert!(refused_picture("image/png", 8_000_000).is_some_and(|why| why.contains("7 MB")));
        assert!(refused_picture("image/svg+xml", 10).is_some_and(|why| why.contains("svg")));
    }

    #[test]
    fn a_reply_is_put_together_from_its_parts() {
        let stream = [
            r#"{"type":"message_start","message":{"content":[],"usage":{"input_tokens":7,"output_tokens":1}}}"#,
            r#"{"type":"content_block_start","index":0,"content_block":{"type":"thinking","thinking":"","signature":""}}"#,
            r#"{"type":"content_block_delta","index":0,"delta":{"type":"signature_delta","signature":"s1"}}"#,
            r#"{"type":"content_block_stop","index":0}"#,
            r#"{"type":"content_block_start","index":1,"content_block":{"type":"text","text":""}}"#,
            r#"{"type":"content_block_delta","index":1,"delta":{"type":"text_delta","text":"Déjà "}}"#,
            r#"{"type":"content_block_delta","index":1,"delta":{"type":"text_delta","text":"vu"}}"#,
            r#"{"type":"ping"}"#,
            r#"{"type":"content_block_start","index":2,"content_block":{"type":"tool_use","id":"t","name":"read","input":{}}}"#,
            r#"{"type":"content_block_delta","index":2,"delta":{"type":"input_json_delta","partial_json":"{\"path\":"}}"#,
            r#"{"type":"content_block_delta","index":2,"delta":{"type":"input_json_delta","partial_json":"\"a\"}"}}"#,
            r#"{"type":"content_block_stop","index":2}"#,
            r#"{"type":"message_delta","delta":{"stop_reason":"tool_use"},"usage":{"output_tokens":9}}"#,
        ]
        .map(|data| format!("event: x\ndata: {data}\n\n"))
        .concat();
        let mut reply = Reply::default();
        // Three bytes at a time, so that lines and letters are cut in the middle.
        stream.as_bytes().chunks(3).for_each(|chunk| reply.read(chunk).unwrap());
        assert!(!reply.ended);
        reply.read(b"data: {\"type\":\"message_stop\"}\n").unwrap();
        let message = reply.whole().unwrap();
        assert_eq!(message["content"][0]["signature"], "s1");
        let response = response_of(&message);
        assert_eq!(
            (response.content.as_str(), &response.tool_calls[0].arguments["path"]),
            ("Déjà vu", &json!("a"))
        );
        assert_eq!(
            response.usage.map(|usage| (usage.input_tokens, usage.output_tokens)),
            Some((7, 9))
        );
        assert!(Reply::default().whole().is_err(), "one that broke off is no reply");
    }

    #[test]
    fn a_refusal_is_told_from_a_reply_that_was_cut_off() {
        let ended = |reason: &str| ending(&json!({ "stop_reason": reason }));
        assert!(matches!(ended("refusal"), Some(Ending::Refused)));
        assert!(matches!(ended("max_tokens"), Some(Ending::CutOff)));
        assert!(ended("end_turn").is_none() && ended("tool_use").is_none());
    }

    #[test]
    fn a_busy_hour_is_waited_for_and_a_spent_budget_is_not() {
        let busy = |status: u16, wait: Option<u64>| ProviderHttpError {
            wait,
            ..ProviderHttpError::new(status, String::new())
        };
        assert_eq!(pause(&busy(429, Some(12)), 0), Some(12));
        assert_eq!(pause(&busy(429, Some(12)), 50), None, "it has waited long enough");
        assert_eq!(pause(&busy(429, None), 0), None);
        assert_eq!(
            (pause(&busy(529, None), 0), pause(&busy(529, None), 2)),
            (Some(2), Some(4))
        );
        assert_eq!(pause(&busy(400, Some(1)), 0), None);
    }

    #[test]
    fn an_answer_gets_the_room_its_prompt_leaves() {
        assert_eq!(room(150_000, 200_000).unwrap(), u64::from(MAX_TOKENS));
        assert_eq!(room(190_000, 200_000).unwrap(), 10_000);
        assert!(room(199_500, 200_000)
            .unwrap_err()
            .to_string()
            .contains("199500 tokens"));
    }

    #[test]
    fn a_model_with_short_replies_is_asked_for_one() {
        let mut body = json!({ "max_tokens": MAX_TOKENS });
        longest(&mut body, &json!({ "max_tokens": 128_000 }));
        assert_eq!(body["max_tokens"], MAX_TOKENS);
        longest(&mut body, &json!({ "max_tokens": 8_192 }));
        assert_eq!(body["max_tokens"], 8_192);
    }

    #[test]
    fn only_the_host_of_claude_speaks_its_api() {
        assert!(is_claude("https://api.anthropic.com/v1"));
        assert!(!is_claude("https://api.anthropic.com.example.net/v1"));
        assert!(is_claude("https://acme.services.ai.azure.com/anthropic/v1"));
        assert!(is_claude("https://bedrock-mantle.eu-west-1.api.aws/anthropic/v1"));
        assert!(is_claude(
            "https://claude.googleapis.com/v1/projects/p/locations/global/workspaces/w/invoke/v1"
        ));
        assert!(!is_claude("https://anthropic.example.com/v1"));
        assert!(!is_claude("https://api.openai.com/v1"));
    }
}
