use super::*;
use std::time::Duration;

const BRIEF: &str = r#"{"purpose":{"text":"A support wiki.","sources":["docs"]},"structure":{"text":"One docs folder.","sources":["docs"]},"vocabulary":{"text":"SLA: the reply time we promise."}}"#;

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
        let (_, status) = call(app, who, "GET", &format!("/v1/workspaces/{workspace_id}/cairn/brief"), Value::Null).await;
        if status["state"] != "preparing" {
            return status;
        }
        tokio::time::sleep(Duration::from_millis(100)).await;
    }
    panic!("the brief never left preparing");
}

#[tokio::test]
async fn a_member_sees_the_state_but_no_sections_and_cannot_sign() {
    let app = router(ServerConfig::for_test(temp_data_dir("brief-member"))).await.unwrap();
    let (owner, _) = register_account(&app, "brief-owner@example.com").await;
    let (member, _) = register_account(&app, "brief-member@example.com").await;
    let workspace_id = create_workspace(&app, &owner).await;
    join(&app, &owner, "workspaces", &workspace_id, "brief-member@example.com", "member").await;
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
    let (status, _) = call(&app, &member, "PUT", &format!("{uri}/sections/purpose"), json!({"body": "x"})).await;
    assert_eq!(status, 403);
}

#[tokio::test]
async fn preparing_needs_a_text_model() {
    let app = router(ServerConfig::for_test(temp_data_dir("brief-no-model"))).await.unwrap();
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
    let app = router(ServerConfig::for_test(temp_data_dir("brief-approve"))).await.unwrap();
    let (owner, _) = register_account(&app, "brief-admin@example.com").await;
    let (member, _) = register_account(&app, "brief-reader@example.com").await;
    let workspace_id = create_workspace(&app, &owner).await;
    join(&app, &owner, "workspaces", &workspace_id, "brief-reader@example.com", "member").await;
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
    assert_eq!(first["draft"]["id"], settled(&app, &owner, &workspace_id).await["draft"]["id"]);

    let ready = settled(&app, &owner, &workspace_id).await;
    assert_eq!(ready["state"], "ready");
    assert_eq!(ready["draft"]["sections"].as_array().unwrap().len(), 3);
    // A member can read the state and nothing of what is written.
    let (_, seen) = call(&app, &member, "GET", &uri, Value::Null).await;
    assert_eq!((seen["state"].as_str(), seen["draft"].is_null()), (Some("ready"), true));

    let (status, edited) = call(&app, &owner, "PUT", &format!("{uri}/sections/purpose"), json!({"body": "The support team's wiki."})).await;
    assert_eq!(status, 200);
    assert_eq!(edited["draft"]["sections"][0]["body"], "The support team's wiki.");
    assert_eq!(edited["draft"]["sections"][0]["edited"], true);
    let (status, _) = call(&app, &owner, "PUT", &format!("{uri}/sections/vocabulary"), json!({"body": null})).await;
    assert_eq!(status, 200);
    let (status, _) = call(&app, &owner, "PUT", &format!("{uri}/sections/nonsense"), json!({"body": "x"})).await;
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
    let app = router(ServerConfig::for_test(temp_data_dir("brief-failed"))).await.unwrap();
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
