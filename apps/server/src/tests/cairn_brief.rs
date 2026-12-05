use super::*;
use std::time::Duration;

const BRIEF: &str = r#"{"purpose":{"text":"A support wiki.","sources":["docs"]},"structure":{"text":"One docs folder.","sources":["docs"]},"vocabulary":{"text":"SLA: the reply time we promise."}}"#;

/// The test configuration with the brief gate on, as every real server has it.
fn gated(data_dir: std::path::PathBuf) -> ServerConfig {
    let mut config = ServerConfig::for_test(data_dir);
    config.cairn_brief_gate = true;
    config
}

/// A stand-in for Ollama that answers every chat with `reply`.
async fn start_ollama_replying(reply: &'static str) -> String {
    use axum::routing::{get, post};
    let app = axum::Router::new()
        .route(
            "/api/tags",
            get(|| async { axum::Json(json!({"models": [{"name": "mock-chat"}]})) }),
        )
        .route(
            "/api/chat",
            post(move || async move { axum::Json(json!({"message": {"role": "assistant", "content": reply}})) }),
        );
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let address = listener.local_addr().unwrap();
    tokio::spawn(async move { axum::serve(listener, app).await.unwrap() });
    format!("http://{address}")
}

async fn call(app: &axum::Router, who: &str, method: &str, uri: &str, body: Value) -> (u16, Value) {
    let response = app.clone().oneshot(json_request(method, uri, who, body)).await.unwrap();
    let status = response.status().as_u16();
    let bytes = to_bytes(response.into_body(), usize::MAX).await.unwrap();
    (status, serde_json::from_slice(&bytes).unwrap_or(Value::Null))
}

async fn give_a_text_model(app: &axum::Router, owner: &str, workspace_id: &str, url: &str) {
    let (status, _) = call(
        app,
        owner,
        "PUT",
        &format!("/v1/workspaces/{workspace_id}/ai-providers"),
        json!({"provider_type": "ollama", "name": "Mock", "base_url": url, "model": "mock-chat", "enabled": true, "purpose": "text"}),
    )
    .await;
    assert_eq!(status, 200);
}

/// Waits for the background job to leave `preparing`.
async fn settled(app: &axum::Router, who: &str, workspace_id: &str) -> Value {
    for _ in 0..60 {
        let (_, status) = call(
            app,
            who,
            "GET",
            &format!("/v1/workspaces/{workspace_id}/cairn/brief"),
            Value::Null,
        )
        .await;
        // A refresh is a draft after a brief in force, so the draft's own state says whether it is still being written.
        if status["state"] != "preparing" && status["draft"]["state"] != "preparing" {
            return status;
        }
        tokio::time::sleep(Duration::from_millis(100)).await;
    }
    panic!("the brief never left preparing");
}

#[tokio::test]
async fn a_member_sees_the_state_but_no_sections_and_cannot_sign() {
    let app = router(gated(temp_data_dir("brief-member"))).await.unwrap();
    let (owner, _) = register_account(&app, "brief-owner@example.com").await;
    let (member, _) = register_account(&app, "brief-member@example.com").await;
    let workspace_id = create_workspace(&app, &owner).await;
    join(
        &app,
        &owner,
        "workspaces",
        &workspace_id,
        "brief-member@example.com",
        "member",
    )
    .await;
    let uri = format!("/v1/workspaces/{workspace_id}/cairn/brief");

    let (status, body) = call(&app, &member, "GET", &uri, Value::Null).await;
    assert_eq!(status, 200);
    assert_eq!(body["state"], "none");
    assert_eq!(body["can_sign"], false);
    assert_eq!(body["draft"], Value::Null);

    for action in ["approve", "reject"] {
        let (status, _) = call(&app, &member, "POST", &format!("{uri}/{action}"), json!({})).await;
        assert_eq!(status, 403, "{action}");
    }
    let (status, _) = call(
        &app,
        &member,
        "PUT",
        &format!("{uri}/sections/purpose"),
        json!({"body": "x"}),
    )
    .await;
    assert_eq!(status, 403);
}

#[tokio::test]
async fn preparing_needs_a_text_model() {
    let app = router(gated(temp_data_dir("brief-no-model"))).await.unwrap();
    let (owner, _) = register_account(&app, "brief-nomodel@example.com").await;
    let workspace_id = create_workspace(&app, &owner).await;
    let uri = format!("/v1/workspaces/{workspace_id}/cairn/brief");
    let (status, _) = call(&app, &owner, "POST", &format!("{uri}/prepare"), json!({})).await;
    assert_eq!(status, 400);
    // Without a text model CAIRN is not held, so nothing is required.
    let (_, body) = call(&app, &owner, "GET", &uri, Value::Null).await;
    assert_eq!(body["required"], false);
}

#[tokio::test]
async fn an_administrator_prepares_edits_and_approves_a_brief() {
    let url = start_ollama_replying(BRIEF).await;
    let app = router(gated(temp_data_dir("brief-approve"))).await.unwrap();
    let (owner, _) = register_account(&app, "brief-admin@example.com").await;
    let (member, _) = register_account(&app, "brief-reader@example.com").await;
    let workspace_id = create_workspace(&app, &owner).await;
    join(
        &app,
        &owner,
        "workspaces",
        &workspace_id,
        "brief-reader@example.com",
        "member",
    )
    .await;
    give_a_text_model(&app, &owner, &workspace_id, &url).await;
    let uri = format!("/v1/workspaces/{workspace_id}/cairn/brief");

    let (_, before) = call(&app, &owner, "GET", &uri, Value::Null).await;
    assert_eq!(before["required"], true);

    // Two people opening CAIRN together start one draft.
    let (status, first) = call(&app, &owner, "POST", &format!("{uri}/prepare"), json!({})).await;
    assert_eq!(status, 200);
    let (status, second) = call(&app, &member, "POST", &format!("{uri}/prepare"), json!({})).await;
    assert_eq!(status, 200);
    assert_eq!(second["draft"], Value::Null, "a member never reads the draft");
    assert_eq!(
        first["draft"]["id"],
        settled(&app, &owner, &workspace_id).await["draft"]["id"]
    );

    let ready = settled(&app, &owner, &workspace_id).await;
    assert_eq!(ready["state"], "ready");
    assert_eq!(ready["draft"]["sections"].as_array().unwrap().len(), 3);
    // A member can read the state and nothing of what is written.
    let (_, seen) = call(&app, &member, "GET", &uri, Value::Null).await;
    assert_eq!((seen["state"].as_str(), seen["draft"].is_null()), (Some("ready"), true));

    let (status, edited) = call(
        &app,
        &owner,
        "PUT",
        &format!("{uri}/sections/purpose"),
        json!({"body": "The support team's wiki."}),
    )
    .await;
    assert_eq!(status, 200);
    assert_eq!(edited["draft"]["sections"][0]["body"], "The support team's wiki.");
    assert_eq!(edited["draft"]["sections"][0]["edited"], true);
    let (status, _) = call(
        &app,
        &owner,
        "PUT",
        &format!("{uri}/sections/vocabulary"),
        json!({"body": null}),
    )
    .await;
    assert_eq!(status, 200);
    let (status, _) = call(
        &app,
        &owner,
        "PUT",
        &format!("{uri}/sections/nonsense"),
        json!({"body": "x"}),
    )
    .await;
    assert_eq!(status, 404);

    let (status, approved) = call(&app, &owner, "POST", &format!("{uri}/approve"), json!({})).await;
    assert_eq!(status, 200);
    assert_eq!(approved["state"], "approved");
    assert_eq!(approved["required"], false);
    assert_eq!(approved["approved"]["sections"].as_array().unwrap().len(), 2);
    // Nothing is left to approve, and a member may not ask for a refresh.
    let (status, _) = call(&app, &owner, "POST", &format!("{uri}/approve"), json!({})).await;
    assert_eq!(status, 409);
    let (status, _) = call(&app, &member, "POST", &format!("{uri}/prepare"), json!({})).await;
    assert_eq!(status, 403);
}

#[tokio::test]
async fn a_reply_that_is_not_a_brief_leaves_a_failed_draft_and_nothing_opens() {
    let url = start_ollama_replying("I am sorry, I cannot do that.").await;
    let app = router(gated(temp_data_dir("brief-failed"))).await.unwrap();
    let (owner, _) = register_account(&app, "brief-failing@example.com").await;
    let workspace_id = create_workspace(&app, &owner).await;
    give_a_text_model(&app, &owner, &workspace_id, &url).await;
    let uri = format!("/v1/workspaces/{workspace_id}/cairn/brief");
    call(&app, &owner, "POST", &format!("{uri}/prepare"), json!({})).await;
    let failed = settled(&app, &owner, &workspace_id).await;
    assert_eq!(failed["state"], "failed");
    assert_eq!(failed["required"], true);
    assert!(failed["error"].as_str().unwrap().contains("brief"));
    let (status, _) = call(&app, &owner, "POST", &format!("{uri}/approve"), json!({})).await;
    assert_eq!(status, 409);
    // A new draft may be started after a failure.
    let (status, _) = call(&app, &owner, "POST", &format!("{uri}/prepare"), json!({})).await;
    assert_eq!(status, 200);
}

#[tokio::test]
async fn chat_is_refused_until_the_brief_is_approved_even_in_an_old_chat() {
    let url = start_ollama_replying(BRIEF).await;
    let app = router(gated(temp_data_dir("brief-gate"))).await.unwrap();
    let (owner, _) = register_account(&app, "brief-gate@example.com").await;
    let workspace_id = create_workspace(&app, &owner).await;
    let messages = format!("/v1/workspaces/{workspace_id}/agent/messages");
    let brief = format!("/v1/workspaces/{workspace_id}/cairn/brief");

    // Before a text model exists nothing is held: a chat starts, answered without AI.
    let (status, first) = call(&app, &owner, "POST", &messages, json!({"message": "hello"})).await;
    assert_eq!(status, 200);
    let conversation_id = first["conversation"]["id"].as_str().unwrap().to_owned();

    // With a text model, a new chat and the old one are both refused.
    give_a_text_model(&app, &owner, &workspace_id, &url).await;
    let (status, refused) = call(&app, &owner, "POST", &messages, json!({"message": "hello"})).await;
    assert_eq!(
        (status, refused["error"]["code"].as_str()),
        (409, Some("cairn_not_ready"))
    );
    let (status, refused) = call(
        &app,
        &owner,
        "POST",
        &messages,
        json!({"message": "again", "conversation_id": conversation_id}),
    )
    .await;
    assert_eq!(
        (status, refused["error"]["code"].as_str()),
        (409, Some("cairn_not_ready"))
    );

    // Preparing and then waiting for review do not open it either.
    call(&app, &owner, "POST", &format!("{brief}/prepare"), json!({})).await;
    let ready = settled(&app, &owner, &workspace_id).await;
    assert_eq!(ready["state"], "ready");
    let (status, _) = call(&app, &owner, "POST", &messages, json!({"message": "hello"})).await;
    assert_eq!(status, 409);

    // Approval opens it for the old chat and for a new one.
    let (status, _) = call(&app, &owner, "POST", &format!("{brief}/approve"), json!({})).await;
    assert_eq!(status, 200);
    let (status, _) = call(
        &app,
        &owner,
        "POST",
        &messages,
        json!({"message": "again", "conversation_id": conversation_id}),
    )
    .await;
    assert_eq!(status, 200);
    let (status, _) = call(&app, &owner, "POST", &messages, json!({"message": "a new chat"})).await;
    assert_eq!(status, 200);
}

#[tokio::test]
async fn a_workspace_without_a_text_model_is_not_held() {
    let app = router(gated(temp_data_dir("brief-not-held"))).await.unwrap();
    let (owner, _) = register_account(&app, "brief-open@example.com").await;
    let workspace_id = create_workspace(&app, &owner).await;
    let (status, _) = call(
        &app,
        &owner,
        "POST",
        &format!("/v1/workspaces/{workspace_id}/agent/messages"),
        json!({"message": "hello"}),
    )
    .await;
    assert_eq!(status, 200);
}

#[tokio::test]
async fn a_refresh_never_closes_chat_and_a_rejected_one_leaves_the_brief_in_force() {
    let url = start_ollama_replying(BRIEF).await;
    let app = router(gated(temp_data_dir("brief-refresh"))).await.unwrap();
    let (owner, _) = register_account(&app, "brief-refresh@example.com").await;
    let workspace_id = create_workspace(&app, &owner).await;
    give_a_text_model(&app, &owner, &workspace_id, &url).await;
    let uri = format!("/v1/workspaces/{workspace_id}/cairn/brief");
    let messages = format!("/v1/workspaces/{workspace_id}/agent/messages");
    call(&app, &owner, "POST", &format!("{uri}/prepare"), json!({})).await;
    settled(&app, &owner, &workspace_id).await;
    call(&app, &owner, "POST", &format!("{uri}/approve"), json!({})).await;

    // The administrator sees how much changed since approval, and asks for a refresh.
    let (_, status) = call(&app, &owner, "GET", &uri, Value::Null).await;
    assert!(status["changes_since"].is_number());
    let (status, refreshed) = call(&app, &owner, "POST", &format!("{uri}/prepare"), json!({})).await;
    assert_eq!(status, 200);
    assert_eq!(refreshed["state"], "approved");
    // While it is written and while it waits, CAIRN stays open.
    let (status, _) = call(&app, &owner, "POST", &messages, json!({"message": "hello"})).await;
    assert_eq!(status, 200);
    let ready = settled(&app, &owner, &workspace_id).await;
    assert_eq!(
        (ready["state"].as_str(), ready["draft"]["state"].as_str()),
        (Some("approved"), Some("ready"))
    );

    // Rejecting the refresh leaves the brief in force, and chat open.
    let (status, rejected) = call(&app, &owner, "POST", &format!("{uri}/reject"), json!({})).await;
    assert_eq!(status, 200);
    assert_eq!(
        (rejected["state"].as_str(), rejected["approved"]["version"].as_i64()),
        (Some("approved"), Some(1))
    );
    let (status, _) = call(&app, &owner, "POST", &messages, json!({"message": "hello again"})).await;
    assert_eq!(status, 200);

    // A second refresh, approved this time, replaces the first.
    call(&app, &owner, "POST", &format!("{uri}/prepare"), json!({})).await;
    settled(&app, &owner, &workspace_id).await;
    let (_, approved) = call(&app, &owner, "POST", &format!("{uri}/approve"), json!({})).await;
    assert_eq!(approved["approved"]["version"], 3);
}
