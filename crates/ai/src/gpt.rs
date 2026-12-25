//! GPT through OpenAI's own API, the Responses API (V0.13.28): its reasoning models do not take tools and reasoning together in the older
//! Chat Completions. Only connections to OpenAI itself speak it; every other server keeps the older style of `openai.rs`, whose
//! client, address checks and error messages are used here too.

use anyhow::{bail, Result};
use serde_json::{json, Value};

use crate::{claude::digest, ChatRequest, ChatResponse, ChatRole, ProviderHttpError, ToolCall, Usage, Written};

/// Whether an address is OpenAI's own, one of its regions included (`eu.api.openai.com`).
pub(crate) fn is_gpt(base_url: &str) -> bool {
    // The contract test stands in for OpenAI on this machine.
    if cfg!(test) && base_url.starts_with("http://127.0.0.1:") && base_url.ends_with("/gpt/v1") {
        return true;
    }
    let host = base_url
        .trim()
        .strip_prefix("https://")
        .and_then(|rest| rest.split('/').next());
    host.is_some_and(|host| host == "api.openai.com" || host.ends_with(".api.openai.com"))
}

/// Names the project or the organization a key works for, when the connection holds one: an older key of a person can have several.
pub(crate) fn with_account(request: reqwest::RequestBuilder, account: Option<&str>) -> reqwest::RequestBuilder {
    match account {
        Some(id) if id.starts_with("org-") => request.header("OpenAI-Organization", id),
        Some(id) => request.header("OpenAI-Project", id),
        None => request,
    }
}

/// A request: the conversation goes with each, and OpenAI is asked to keep none of it.
pub(crate) fn asking(model: &str, input: Value) -> Value {
    json!({ "model": model, "input": input, "store": false, "stream": true })
}

/// The conversation in the API's shape: the system text apart, and a call and its result as items of their own.
///
/// The reasoning that led to a call comes sealed and is sent back with it, so a long run keeps its thread. It counts only after the very
/// text it answered, so a turn goes back as it was written while all before it is the same.
pub(crate) fn body_of(model: &str, request: &ChatRequest) -> Value {
    let mut system: Vec<&str> = Vec::new();
    let mut input: Vec<Value> = Vec::new();
    for message in &request.messages {
        match message.role {
            ChatRole::System => system.push(&message.content),
            ChatRole::User => input.push(json!({ "role": "user", "content": message.content })),
            ChatRole::Tool => input.push(json!({
                "type": "function_call_output", "call_id": message.tool_call_id, "output": message.content,
            })),
            ChatRole::Assistant => {
                let before = digest(model, "", &Value::Null, &input);
                if let Some(written) = message.written.as_ref().filter(|written| written.after == before) {
                    input.extend(written.blocks.iter().cloned());
                    continue;
                }
                if !message.content.trim().is_empty() {
                    input.push(json!({ "role": "assistant", "content": message.content }));
                }
                input.extend(message.tool_calls.iter().map(|call| {
                    let arguments = call.arguments.to_string();
                    json!({ "type": "function_call", "call_id": call.id, "name": call.name, "arguments": arguments })
                }));
            }
        }
    }
    let mut body = asking(model, Value::Array(input));
    if !system.is_empty() {
        body["instructions"] = json!(system.join("\n\n"));
    }
    if !request.tools.is_empty() {
        let tools = request.tools.iter().map(|tool| {
            // Said for each, since OpenAI would otherwise make every argument required.
            json!({ "type": "function", "name": tool.name, "description": tool.description,
                "parameters": tool.parameters, "strict": is_strict(&tool.parameters) })
        });
        body["tools"] = tools.collect();
    }
    // A small step of CAIRN's own asks for little effort; an answer keeps the model's default. A model that takes none is asked again
    // without it.
    if let Some(effort) = request.options["effort"].as_str() {
        body["reasoning"] = json!({ "effort": effort });
    }
    let shape = &request.options["shape"];
    if shape.is_object() {
        body["text"] = json!({ "format": {
            "type": "json_schema", "name": "answer", "strict": is_strict(shape), "schema": shape,
        } });
    }
    body
}

/// Whether OpenAI can hold a call to this schema: every object is closed and every field of it required.
pub(crate) fn is_strict(schema: &Value) -> bool {
    let closed = match schema["properties"].as_object() {
        Some(fields) => {
            let required = schema["required"].as_array();
            let needs = |name: &String| required.is_some_and(|names| names.iter().any(|needed| needed == name));
            schema["additionalProperties"] == false && fields.keys().all(needs) && fields.values().all(is_strict)
        }
        None => schema["type"] != "object",
    };
    closed && (schema["items"].is_null() || is_strict(&schema["items"]))
}

/// The turn to send back with the next request, when it holds reasoning that led to a call; `body` is the request it answered.
pub(crate) fn written(body: &Value, answer: &Value) -> Option<Written> {
    let items = answer["output"].as_array()?;
    let has = |kind: &str| items.iter().any(|item| item["type"] == kind);
    if answer["status"] != "completed" || !has("reasoning") || !has("function_call") {
        return None;
    }
    let after = digest(body["model"].as_str()?, "", &Value::Null, body["input"].as_array()?);
    Some(Written {
        blocks: items.clone(),
        after,
    })
}

/// The reply from its events: the last one holds it whole. It is asked for as events because a long one would otherwise leave the
/// connection silent for minutes, and some networks cut that.
/// shortcut: the words are shown when the reply is whole; pass each part on when the chat itself streams.
pub(crate) fn whole(events: &[u8]) -> Result<Value> {
    for line in events.split(|byte| *byte == b'\n') {
        let Some(data) = line.strip_prefix(b"data:") else {
            continue;
        };
        let Ok(mut event) = serde_json::from_slice::<Value>(data) else {
            continue;
        };
        match event["type"].as_str().unwrap_or_default() {
            "response.completed" | "response.incomplete" => return Ok(event["response"].take()),
            "response.failed" | "error" => {
                let error = if event["response"].is_object() {
                    &event["response"]["error"]
                } else {
                    &event
                };
                tracing::warn!(code = %error["code"], detail = %error["message"], "OpenAI broke off a reply");
                return Err(
                    ProviderHttpError::new(500, "OpenAI broke off its reply. Try again shortly.".to_owned()).into(),
                );
            }
            _ => {}
        }
    }
    bail!("the connection to OpenAI broke off before its reply was whole")
}

/// A reply that was cut off can end inside a call, so none of its calls is run.
pub(crate) fn response_of(answer: &Value) -> ChatResponse {
    let whole = answer["status"] == "completed";
    let mut response = ChatResponse::text("");
    for item in answer["output"].as_array().into_iter().flatten() {
        match item["type"].as_str() {
            Some("message") => {
                for part in item["content"].as_array().into_iter().flatten() {
                    response.content.push_str(part["text"].as_str().unwrap_or_default());
                }
            }
            Some("function_call") if whole => response.tool_calls.push(ToolCall {
                id: item["call_id"].as_str().unwrap_or_default().to_owned(),
                name: item["name"].as_str().unwrap_or_default().to_owned(),
                arguments: serde_json::from_str(item["arguments"].as_str().unwrap_or_default()).unwrap_or(json!({})),
            }),
            _ => {}
        }
    }
    response.content = response.content.trim().to_owned();
    response.usage = usage_of(&answer["usage"]);
    response
}

/// Why a picture cannot be sent, said before it is.
pub(crate) fn refused_picture(mime_type: &str, bytes: usize) -> Option<String> {
    if mime_type == crate::PDF {
        return (bytes > crate::PDF_BYTES).then(|| crate::PDF_TOO_LARGE.to_owned());
    }
    (!["image/jpeg", "image/png", "image/gif", "image/webp"].contains(&mime_type))
        .then(|| format!("GPT reads JPEG, PNG, GIF and WebP pictures, and this one is {mime_type}."))
}

/// How a reply ended, in words for a person, when it ended early (V0.13.37).
pub(crate) fn ending(answer: &Value) -> Option<&'static str> {
    let items = answer["output"].as_array().into_iter().flatten();
    let mut parts = items.filter_map(|item| item["content"].as_array()).flatten();
    if parts.any(|part| part["type"] == "refusal") {
        return Some("GPT declined to answer this. Ask it in another way, or choose another model.");
    }
    match answer["incomplete_details"]["reason"].as_str()? {
        "content_filter" => {
            Some("OpenAI's filter stopped this answer. Ask it in another way, or choose another model.")
        }
        "max_output_tokens" => Some(crate::claude::CUT_OFF),
        _ => None,
    }
}

/// OpenAI keeps the start of a prompt by itself for a while; what it still had is a part of `input_tokens`.
fn usage_of(usage: &Value) -> Option<Usage> {
    let count = |path: &str| {
        usage
            .pointer(path)
            .and_then(Value::as_u64)
            .unwrap_or_default()
            .min(u64::from(u32::MAX)) as u32
    };
    usage.is_object().then(|| Usage {
        input_tokens: count("/input_tokens"),
        output_tokens: count("/output_tokens"),
        cached_tokens: count("/input_tokens_details/cached_tokens"),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{ChatMessage, ToolSpec};

    fn asked(messages: Vec<ChatMessage>) -> ChatRequest {
        let read = ToolSpec {
            name: "read".to_owned(),
            description: "Reads a file.".to_owned(),
            parameters: json!({ "type": "object", "properties": { "path": { "type": "string" } } }),
        };
        ChatRequest {
            messages,
            tools: vec![read],
            options: json!({ "temperature": 0.2 }),
        }
    }

    fn turn() -> Vec<ChatMessage> {
        let call = ToolCall {
            id: "c1".to_owned(),
            name: "read".to_owned(),
            arguments: json!({ "path": "a" }),
        };
        vec![
            ChatMessage::new(ChatRole::System, "Be brief."),
            ChatMessage::new(ChatRole::User, "What does a say?"),
            ChatMessage::assistant_calls("", vec![call]),
            ChatMessage::tool_result("c1", "one"),
        ]
    }

    #[test]
    fn a_chat_with_tools_is_sent_in_the_shape_of_the_responses_api() {
        let body = body_of("gpt-x", &asked(turn()));
        assert_eq!(body["instructions"], "Be brief.");
        assert_eq!(
            body["input"],
            json!([
                { "role": "user", "content": "What does a say?" },
                { "type": "function_call", "call_id": "c1", "name": "read", "arguments": "{\"path\":\"a\"}" },
                { "type": "function_call_output", "call_id": "c1", "output": "one" },
            ])
        );
        assert_eq!(
            body["tools"][0]["name"], "read",
            "the tool is flat, not under `function`"
        );
        assert!(body.get("temperature").is_none(), "its reasoning models refuse one");
    }

    #[test]
    fn no_request_depends_on_what_openai_keeps() {
        let body = body_of("gpt-x", &asked(turn()));
        assert_eq!(body["store"], false);
        for kept in ["previous_response_id", "conversation", "background"] {
            assert!(body.get(kept).is_none(), "{kept} needs a conversation kept at OpenAI");
        }
    }

    #[test]
    fn reasoning_goes_back_with_its_call_until_the_text_before_it_changes() {
        let mut messages = turn();
        let body = body_of("gpt-x", &asked(messages[..2].to_vec()));
        let output = json!([
            { "type": "reasoning", "id": "rs_1", "summary": [], "encrypted_content": "sealed" },
            { "type": "function_call", "call_id": "c1", "name": "read", "arguments": "{}" },
        ]);
        messages[2].written = written(&body, &json!({ "status": "completed", "output": output }));
        let next = body_of("gpt-x", &asked(messages.clone()));
        assert_eq!(next["input"][1], output[0], "unchanged, before its call");
        assert_eq!(next["input"][3]["type"], "function_call_output");
        messages[1].content = "Another question".to_owned();
        assert_eq!(body_of("gpt-x", &asked(messages))["input"][1]["type"], "function_call");
    }

    #[test]
    fn a_tool_is_strict_only_when_its_schema_qualifies() {
        let schema = |required: Value, closed: bool| {
            json!({ "type": "object", "properties": { "path": { "type": "string" }, "lines": { "type": "integer" } },
                "required": required, "additionalProperties": !closed })
        };
        assert!(is_strict(&schema(json!(["path", "lines"]), true)));
        assert!(
            !is_strict(&schema(json!(["path"]), true)),
            "an argument that may be left out"
        );
        assert!(!is_strict(&schema(json!(["path", "lines"]), false)));
        assert!(!is_strict(&json!({ "type": "array", "items": { "type": "object" } })));
    }

    #[test]
    fn only_a_step_that_asks_for_it_names_its_effort() {
        let mut request = asked(turn());
        assert!(body_of("gpt-x", &request).get("reasoning").is_none());
        request.options = json!({ "effort": "low" });
        assert_eq!(body_of("gpt-x", &request)["reasoning"]["effort"], "low");
    }

    #[test]
    fn an_answer_that_has_to_be_json_is_held_to_its_shape() {
        let mut request = asked(turn());
        assert!(body_of("gpt-x", &request).get("text").is_none());
        request.options = json!({ "shape": { "type": "object", "properties": {}, "additionalProperties": false } });
        let format = body_of("gpt-x", &request)["text"]["format"].clone();
        assert_eq!(
            (&format["type"], &format["strict"]),
            (&json!("json_schema"), &json!(true))
        );
        assert_eq!(format["schema"], request.options["shape"]);
    }

    #[test]
    fn a_picture_of_another_kind_is_not_sent() {
        assert!(refused_picture("image/png", 10).is_none());
        assert!(refused_picture("image/svg+xml", 10).unwrap().contains("image/svg+xml"));
    }

    #[test]
    fn a_reply_is_read_from_its_last_event_and_a_cut_stream_is_an_error() {
        let start = "event: response.created\ndata: {\"type\":\"response.created\",\"response\":{\"status\":\"in_progress\"}}\n\n";
        let end = "event: response.completed\ndata: {\"type\":\"response.completed\",\"response\":{\"status\":\"completed\"}}\n\n";
        assert_eq!(
            whole(format!("{start}{end}").as_bytes()).unwrap()["status"],
            "completed"
        );
        assert!(whole(start.as_bytes()).unwrap_err().to_string().contains("broke off"));
        assert!(whole(b"data: {\"type\":\"error\",\"code\":\"server_error\",\"message\":\"x\"}\n").is_err());
    }

    #[test]
    fn a_reply_that_ended_early_says_why() {
        let refused = json!({ "status": "completed", "output": [{ "type": "message", "content": [{ "type": "refusal", "refusal": "No." }] }] });
        assert!(ending(&refused).unwrap().contains("declined"));
        let cut =
            |reason: &str| json!({ "status": "incomplete", "incomplete_details": { "reason": reason }, "output": [] });
        assert!(ending(&cut("content_filter")).unwrap().contains("filter"));
        assert!(ending(&cut("max_output_tokens")).unwrap().contains("cut off"));
        assert!(ending(&json!({ "status": "completed", "incomplete_details": null, "output": [] })).is_none());
    }

    #[test]
    fn an_id_goes_in_the_header_of_its_kind() {
        let sent = |id: Option<&str>, header: &str| {
            let request = with_account(reqwest::Client::new().get("https://api.openai.com/v1/models"), id);
            request.build().unwrap().headers().get(header).is_some()
        };
        assert!(sent(Some("proj_1"), "OpenAI-Project") && !sent(Some("proj_1"), "OpenAI-Organization"));
        assert!(sent(Some("org-1"), "OpenAI-Organization") && !sent(None, "OpenAI-Project"));
    }

    #[test]
    fn only_openai_itself_is_asked_through_the_responses_api() {
        assert!(is_gpt("https://api.openai.com/v1") && is_gpt("https://eu.api.openai.com/v1"));
        for other in [
            "https://api.groq.com/openai/v1",
            "https://api.moonshot.ai/v1",
            "https://generativelanguage.googleapis.com/v1beta/openai",
            "https://api.openai.com.example.org/v1",
            "http://127.0.0.1:8000/v1",
        ] {
            assert!(!is_gpt(other), "{other} keeps Chat Completions");
        }
    }

    #[test]
    fn a_reply_gives_its_text_and_calls_and_a_cut_one_no_calls() {
        let mut answer = json!({ "status": "completed", "output": [
            { "type": "reasoning", "summary": [] },
            { "type": "message", "content": [{ "type": "output_text", "text": "Let me look." }] },
            { "type": "function_call", "call_id": "c1", "name": "read", "arguments": "{\"path\":\"a\"}" },
        ], "usage": { "input_tokens": 9, "output_tokens": 4, "input_tokens_details": { "cached_tokens": 6 } } });
        let response = response_of(&answer);
        assert_eq!(response.content, "Let me look.");
        assert_eq!(response.tool_calls[0].arguments, json!({ "path": "a" }));
        let usage = response.usage.unwrap();
        assert_eq!((usage.input_tokens, usage.cached_tokens), (9, 6));
        answer["status"] = json!("incomplete");
        assert!(response_of(&answer).tool_calls.is_empty());
    }
}
