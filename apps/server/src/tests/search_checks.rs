//! Test questions (V0.14.7): administrators keep them and run them; nobody else sees them.

use super::knowledge_fixture::knowledge_fixture;
use super::*;

#[tokio::test]
async fn an_administrator_keeps_questions_and_runs_them() {
    let fixture = knowledge_fixture("search-checks").await;
    let uri = format!("/v1/workspaces/{}/search-checks", fixture.workspace_id);
    let call = |method: &'static str, uri: String, who: String, body: Value| {
        let app = fixture.app.clone();
        async move { app.oneshot(json_request(method, &uri, &who, body)).await.unwrap() }
    };
    let question = json!({"query": "Deploy checklist", "artifact_id": fixture.current_id});
    for who in [&fixture.member, &fixture.guest] {
        assert_eq!(
            call("POST", uri.clone(), who.clone(), question.clone()).await.status(),
            403
        );
        assert_eq!(
            call("POST", format!("{uri}/run"), who.clone(), json!({}))
                .await
                .status(),
            403
        );
    }
    for wrong in [
        json!({"query": " ", "artifact_id": fixture.current_id}),
        json!({"query": "x".repeat(600), "artifact_id": fixture.current_id}),
    ] {
        assert_eq!(
            call("POST", uri.clone(), fixture.owner.clone(), wrong).await.status(),
            400
        );
    }
    let elsewhere = json!({"query": "x", "artifact_id": "elsewhere"});
    assert_eq!(
        call("POST", uri.clone(), fixture.owner.clone(), elsewhere)
            .await
            .status(),
        404
    );

    let kept = call("POST", uri.clone(), fixture.owner.clone(), question).await;
    assert_eq!(kept.status(), 201);
    assert!(response_json(kept).await[0]["place"].is_null());
    let run = response_json(call("POST", format!("{uri}/run"), fixture.owner.clone(), json!({})).await).await;
    assert!(run[0]["place"].as_i64().unwrap() > 0);
    let id = run[0]["id"].as_str().unwrap();
    let gone = call("DELETE", format!("{uri}/{id}"), fixture.owner.clone(), json!({})).await;
    assert_eq!(gone.status(), 204);
}
