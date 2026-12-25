//! What every adapter does alike (V0.13.86): one set of answers, in the words of each API, from a server on this machine. A new adapter is
//! done when it is in `Speaks` and passes. No key and no network. OpenRouter speaks as `Chat` does, and only to its own address.

use std::time::Duration;

use serde_json::{json, Value};
use tokio::io::{AsyncReadExt, AsyncWriteExt};

use crate::{
    claude::ClaudeProvider, openai::OpenAiCompatibleProvider, AiProvider, ChatMessage, ChatRequest, ChatResponse,
    ChatRole, OllamaProvider, ProviderHttpError, ProviderSettings, ToolSpec,
};

#[derive(Debug, Clone, Copy)]
enum Speaks {
    Ollama,
    Chat,
    Gpt,
    Claude,
}

const ALL: [Speaks; 4] = [Speaks::Ollama, Speaks::Chat, Speaks::Gpt, Speaks::Claude];

/// How a reply ends.
#[derive(Clone, Copy, PartialEq)]
enum Ends {
    Whole,
    WithACall,
    Cut,
}

fn events(events: &[Value]) -> String {
    events.iter().map(|event| format!("data: {event}\n\n")).collect()
}

/// "Yes." or a call of `search`, as the API writes it.
fn reply(speaks: Speaks, ends: Ends) -> String {
    let call = ends == Ends::WithACall;
    let words = if call { "" } else { "Yes." };
    let cut = ends == Ends::Cut;
    match speaks {
        Speaks::Ollama => {
            let calls = json!([{ "function": { "name": "search", "arguments": { "query": "x" } } }]);
            json!({
                "message": { "content": words, "tool_calls": if call { calls } else { json!([]) } },
                "done_reason": if cut { "length" } else { "stop" }, "prompt_eval_count": 5, "eval_count": 2,
            })
            .to_string()
        }
        Speaks::Chat => {
            let calls = json!([{ "id": "c1", "function": { "name": "search", "arguments": "{\"query\":\"x\"}" } }]);
            let end = match ends {
                Ends::Whole => "stop",
                Ends::WithACall => "tool_calls",
                Ends::Cut => "length",
            };
            json!({
                "choices": [{
                    "message": { "content": words, "tool_calls": if call { calls } else { Value::Null } },
                    "finish_reason": end,
                }],
                "usage": { "prompt_tokens": 5, "completion_tokens": 2 },
            })
            .to_string()
        }
        Speaks::Gpt => {
            let item = if call {
                json!({ "type": "function_call", "call_id": "c1", "name": "search", "arguments": "{\"query\":\"x\"}" })
            } else {
                json!({ "type": "message", "content": [{ "type": "output_text", "text": words }] })
            };
            let (kind, status) = match cut {
                true => ("response.incomplete", "incomplete"),
                false => ("response.completed", "completed"),
            };
            let reason = if cut {
                json!({ "reason": "max_output_tokens" })
            } else {
                Value::Null
            };
            events(&[json!({ "type": kind, "response": {
                "status": status, "incomplete_details": reason, "output": [item],
                "usage": { "input_tokens": 5, "output_tokens": 2 },
            } })])
        }
        Speaks::Claude => {
            let (block, delta) = if call {
                (
                    json!({ "type": "tool_use", "id": "c1", "name": "search", "input": {} }),
                    json!({ "type": "input_json_delta", "partial_json": "{\"query\":\"x\"}" }),
                )
            } else {
                (
                    json!({ "type": "text", "text": "" }),
                    json!({ "type": "text_delta", "text": words }),
                )
            };
            let end = match ends {
                Ends::Whole => "end_turn",
                Ends::WithACall => "tool_use",
                Ends::Cut => "max_tokens",
            };
            events(&[
                json!({ "type": "message_start", "message": { "content": [], "usage": { "input_tokens": 5 } } }),
                json!({ "type": "content_block_start", "index": 0, "content_block": block }),
                json!({ "type": "content_block_delta", "index": 0, "delta": delta }),
                json!({ "type": "content_block_stop", "index": 0 }),
                json!({ "type": "message_delta", "delta": { "stop_reason": end }, "usage": { "output_tokens": 2 } }),
                json!({ "type": "message_stop" }),
            ])
        }
    }
}

/// What the server does with every request.
#[derive(Clone)]
enum Serves {
    Answer(u16, String),
    /// Begins an answer and never ends it.
    Endless,
    /// Takes the request and says nothing.
    Silent,
}

async fn serve(serves: Serves) -> u16 {
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let port = listener.local_addr().unwrap().port();
    tokio::spawn(async move {
        while let Ok((mut stream, _)) = listener.accept().await {
            let serves = serves.clone();
            tokio::spawn(async move {
                let mut asked = Vec::new();
                let mut buffer = [0u8; 4096];
                loop {
                    let Ok(read) = stream.read(&mut buffer).await else {
                        return;
                    };
                    asked.extend_from_slice(&buffer[..read]);
                    if read == 0 || asked.starts_with(b"GET ") || asked.ends_with(b"}") {
                        break;
                    }
                }
                match serves {
                    Serves::Answer(status, body) => {
                        let length = body.len();
                        let head =
                            format!("HTTP/1.1 {status} x\r\ncontent-length: {length}\r\nconnection: close\r\n\r\n");
                        let _ = stream.write_all(format!("{head}{body}").as_bytes()).await;
                    }
                    Serves::Endless => {
                        let _ = stream.write_all(b"HTTP/1.1 200 x\r\nconnection: close\r\n\r\n").await;
                        let filler = vec![b' '; 1024 * 1024];
                        while stream.write_all(&filler).await.is_ok() {}
                    }
                    Serves::Silent => tokio::time::sleep(Duration::from_secs(60)).await,
                }
            });
        }
    });
    port
}

async fn ask(speaks: Speaks, port: u16) -> anyhow::Result<ChatResponse> {
    let path = match speaks {
        Speaks::Ollama => "",
        // The one address on this machine that is taken for OpenAI's own, in tests only.
        Speaks::Gpt => "/gpt/v1",
        Speaks::Chat | Speaks::Claude => "/v1",
    };
    let settings = ProviderSettings {
        id: "p".to_owned(),
        workspace_id: None,
        provider_type: match speaks {
            Speaks::Ollama => "ollama",
            _ => "openai_compatible",
        }
        .to_owned(),
        name: "Test".to_owned(),
        base_url: Some(format!("http://127.0.0.1:{port}{path}")),
        model: Some("m".to_owned()),
        embedding_model: None,
        enabled: true,
        metadata: json!({}),
        api_key: None,
    };
    match speaks {
        Speaks::Ollama => OllamaProvider::from_settings(settings)?.chat(question()).await,
        Speaks::Claude => ClaudeProvider::from_settings(settings)?.chat(question()).await,
        Speaks::Chat | Speaks::Gpt => {
            OpenAiCompatibleProvider::from_settings(settings)?
                .chat(question())
                .await
        }
    }
}

fn question() -> ChatRequest {
    ChatRequest {
        messages: vec![ChatMessage::new(ChatRole::User, "Ready?")],
        tools: vec![ToolSpec {
            name: "search".to_owned(),
            description: "Searches.".to_owned(),
            parameters: json!({ "type": "object", "properties": { "query": { "type": "string" } }, "required": ["query"] }),
        }],
        options: json!({}),
    }
}

#[tokio::test]
async fn every_adapter_reads_an_answer_a_call_and_an_answer_that_was_cut() {
    for speaks in ALL {
        let answer = |ends| async move {
            let port = serve(Serves::Answer(200, reply(speaks, ends))).await;
            ask(speaks, port).await.unwrap()
        };
        let whole = answer(Ends::Whole).await;
        assert_eq!(whole.content, "Yes.", "{speaks:?}");
        let usage = whole.usage.unwrap();
        assert_eq!((usage.input_tokens, usage.output_tokens), (5, 2), "{speaks:?}");

        let called = answer(Ends::WithACall).await;
        assert_eq!(called.tool_calls.len(), 1, "{speaks:?}");
        assert_eq!(called.tool_calls[0].name, "search", "{speaks:?}");
        assert_eq!(called.tool_calls[0].arguments, json!({ "query": "x" }), "{speaks:?}");

        let cut = answer(Ends::Cut).await.content;
        assert!(
            cut.starts_with("Yes.") && cut.contains(crate::claude::CUT_OFF),
            "{speaks:?}: {cut}"
        );
    }
}

#[tokio::test]
async fn every_adapter_says_the_same_of_a_refusal() {
    // No credit is told apart by its words, whatever status a provider gives it.
    let no_credit = r#"{"error":{"message":"insufficient_quota"}}"#;
    for (status, body, meant) in [
        (401, "{}", 401),
        (429, "{}", 429),
        (429, no_credit, 402),
        (500, "{}", 500),
    ] {
        for speaks in ALL {
            let port = serve(Serves::Answer(status, body.to_owned())).await;
            let error = ask(speaks, port).await.unwrap_err();
            let refusal = error.downcast_ref::<ProviderHttpError>();
            assert_eq!(
                refusal.map(|refusal| refusal.status),
                Some(meant),
                "{speaks:?} {status}: {error:#}"
            );
            assert!(
                !format!("{error:#}").contains("insufficient_quota"),
                "{speaks:?}: {error:#}"
            );
        }
    }
}

#[tokio::test]
async fn no_adapter_takes_half_an_answer_or_one_without_end() {
    for speaks in ALL {
        let whole = reply(speaks, Ends::Whole);
        let half = whole[..whole.len() / 2].to_owned();
        let port = serve(Serves::Answer(200, half)).await;
        assert!(ask(speaks, port).await.is_err(), "{speaks:?}: half");

        let port = serve(Serves::Endless).await;
        assert!(ask(speaks, port).await.is_err(), "{speaks:?}: endless");

        // One that says nothing is left when the run ends, so the wait is the run's to end.
        let port = serve(Serves::Silent).await;
        let waited = tokio::time::timeout(Duration::from_millis(300), ask(speaks, port));
        assert!(waited.await.is_err(), "{speaks:?}: silent");
    }
}
