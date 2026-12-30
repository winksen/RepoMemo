//! Write preconditions (V0.6.18): the check that a file was not changed since it was opened is part of the write, so two
//! uploads that both started from the same state cannot both succeed.

use super::knowledge_fixture::knowledge_fixture;
use super::*;

#[tokio::test]
async fn of_two_uploads_from_the_same_state_exactly_one_is_stored() {
    let fixture = knowledge_fixture("write-preconditions").await;
    let app = fixture.app.clone();
    let id = fixture.current_id.clone();
    let detail = response_json(
        app.clone()
            .oneshot(auth_request("GET", &format!("/v1/artifacts/{id}"), &fixture.owner))
            .await
            .unwrap(),
    )
    .await;
    let seen = detail["summary"]["updated_at"].as_str().unwrap().to_owned();
    // A new version keeps the kind of file it replaces.
    let path = detail["summary"]["path"].as_str().unwrap().to_owned();
    let upload = |body: &'static str| {
        let request = Request::builder()
            .method("POST")
            .uri(format!("/v1/artifacts/{id}/versions"))
            .header("authorization", &fixture.owner)
            .header("x-repomemo-expected-updated-at", &seen)
            .header("x-repomemo-filename", &path)
            .body(Body::from(body))
            .unwrap();
        let app = app.clone();
        async move { app.oneshot(request).await.unwrap().status().as_u16() }
    };
    let (first, second) = tokio::join!(
        upload("# First writer\n\nFrom one editor."),
        upload("# Second writer\n\nFrom another.")
    );
    let mut results = [first, second];
    results.sort_unstable();
    assert_eq!(
        results,
        [200, 409],
        "one upload is stored and the other is refused, not overwritten"
    );

    // The file has exactly one new version, and a client that names no state still writes unchecked (docs/API.md).
    let versions = response_json(
        app.clone()
            .oneshot(auth_request(
                "GET",
                &format!("/v1/artifacts/{id}/versions"),
                &fixture.owner,
            ))
            .await
            .unwrap(),
    )
    .await;
    assert_eq!(versions.as_array().unwrap().len(), 2, "{versions}");
    let unchecked = Request::builder()
        .method("POST")
        .uri(format!("/v1/artifacts/{id}/versions"))
        .header("authorization", &fixture.owner)
        .header("x-repomemo-filename", &path)
        .body(Body::from("# Third writer\n\nNames no state."))
        .unwrap();
    assert_eq!(app.clone().oneshot(unchecked).await.unwrap().status(), 200);
    let _ = std::fs::remove_dir_all(&fixture.data_dir);
}

/// V0.12.160: a creating request sent again with its `Idempotency-Key` makes nothing twice.
#[tokio::test]
async fn a_repeated_creating_request_gets_the_first_answer() {
    let app = router(ServerConfig::for_test(temp_data_dir("idempotency")))
        .await
        .unwrap();
    let (ada, _) = register_account(&app, "repeat-ada@example.com").await;
    let (bob, _) = register_account(&app, "repeat-bob@example.com").await;
    let workspace_id = create_workspace(&app, &ada).await;
    let tasks = format!("/v1/workspaces/{workspace_id}/tasks");
    let send = |who: &str, title: &str| {
        let mut request = json_request("POST", &tasks, who, json!({ "title": title }));
        request.headers_mut().insert("idempotency-key", "one".parse().unwrap());
        app.clone().oneshot(request)
    };
    // A refused request does not use the key up.
    assert_eq!(send(&ada, "").await.unwrap().status(), 400);
    let first = send(&ada, "Write it down").await.unwrap();
    assert_eq!(first.status(), 201);
    let first = response_json(first).await;
    let again = send(&ada, "Write it down").await.unwrap();
    assert_eq!(again.status(), 201);
    assert_eq!(again.headers()["idempotency-replayed"], "true");
    assert_eq!(response_json(again).await, first);
    let other = send(&ada, "Something else").await.unwrap();
    assert_eq!(other.status(), 422);
    assert_eq!(response_json(other).await["error"]["code"], "idempotency_key_reused");
    // The key is the caller's own: another person's is another key.
    assert_eq!(send(&bob, "Write it down").await.unwrap().status(), 403);
    let listed = app.clone().oneshot(auth_request("GET", &tasks, &ada)).await.unwrap();
    assert_eq!(response_json(listed).await.as_array().unwrap().len(), 1);
}

/// V0.12.161: something read again with its tag is not sent again until it changes.
#[tokio::test]
async fn an_unchanged_read_is_answered_without_a_body() {
    let app = router(ServerConfig::for_test(temp_data_dir("conditional")))
        .await
        .unwrap();
    let (ada, _) = register_account(&app, "tag-ada@example.com").await;
    let (bob, _) = register_account(&app, "tag-bob@example.com").await;
    let workspace_id = create_workspace(&app, &ada).await;
    let tasks = format!("/v1/workspaces/{workspace_id}/tasks");
    let made = json_request("POST", &tasks, &ada, json!({ "title": "Poll me" }));
    let task = response_json(app.clone().oneshot(made).await.unwrap()).await;
    let path = format!("/v1/tasks/{}", task["id"].as_str().unwrap());
    let read = |who: &str, tag: Option<&str>| {
        let mut request = auth_request("GET", &path, who);
        if let Some(tag) = tag {
            request.headers_mut().insert("if-none-match", tag.parse().unwrap());
        }
        app.clone().oneshot(request)
    };
    let first = read(&ada, None).await.unwrap();
    assert_eq!(first.status(), 200);
    let tag = first.headers()["etag"].to_str().unwrap().to_owned();
    let again = read(&ada, Some(&tag)).await.unwrap();
    assert_eq!(again.status(), 304);
    assert!(axum::body::to_bytes(again.into_body(), 1024).await.unwrap().is_empty());
    // The tag gives nothing to somebody who may not read it.
    assert_eq!(read(&bob, Some(&tag)).await.unwrap().status(), 403);
    let change = json!({ "title": "Changed", "status": "open", "priority": "medium" });
    let changed = app
        .clone()
        .oneshot(json_request("PUT", &path, &ada, change))
        .await
        .unwrap();
    assert_eq!(changed.status(), 200);
    assert_eq!(read(&ada, Some(&tag)).await.unwrap().status(), 200);
}

/// V0.12.175: one field is changed without sending the rest.
#[tokio::test]
async fn a_patch_changes_the_fields_it_names_and_keeps_the_others() {
    let app = router(ServerConfig::for_test(temp_data_dir("patches"))).await.unwrap();
    let (ada, _) = register_account(&app, "patch-ada@example.com").await;
    let (bob, _) = register_account(&app, "patch-bob@example.com").await;
    let workspace_id = create_workspace(&app, &ada).await;
    let send = |who: &str, method: &str, path: String, body: Value| {
        app.clone().oneshot(json_request(method, &path, who, body))
    };
    let make = |kind: &str, body: Value| send(&ada, "POST", format!("/v1/workspaces/{workspace_id}/{kind}"), body);

    let project = response_json(
        make("projects", json!({ "name": "Port", "goal": "Move it" }))
            .await
            .unwrap(),
    )
    .await;
    let project_path = format!("/v1/projects/{}", project["id"].as_str().unwrap());
    let changed = send(&ada, "PATCH", project_path, json!({ "status": "on_hold" }))
        .await
        .unwrap();
    let changed = response_json(changed).await;
    assert_eq!(
        (&changed["name"], &changed["goal"]),
        (&json!("Port"), &json!("Move it"))
    );
    assert_eq!(changed["status"], "on_hold");

    let task = json!({ "title": "Write", "description": "All of it", "status": "open", "priority": "low",
        "project_id": project["id"] });
    let task = response_json(make("tasks", task).await.unwrap()).await;
    let path = format!("/v1/tasks/{}", task["id"].as_str().unwrap());
    let done = send(&ada, "PATCH", path.clone(), json!({ "status": "done" }))
        .await
        .unwrap();
    let done = response_json(done).await;
    assert_eq!((&done["status"], &done["state_id"]), (&json!("done"), &json!("done")));
    assert_eq!(
        (&done["description"], &done["project_id"]),
        (&json!("All of it"), &project["id"])
    );
    let out = send(&ada, "PATCH", path.clone(), json!({ "project_id": null }))
        .await
        .unwrap();
    assert_eq!(response_json(out).await["project_id"], Value::Null);
    let old = json!({ "title": "Late", "expected_version": 1 });
    assert_eq!(send(&ada, "PATCH", path.clone(), old).await.unwrap().status(), 409);
    let misspelt = send(&ada, "PATCH", path.clone(), json!({ "titel": "x" }))
        .await
        .unwrap();
    assert_eq!(misspelt.status(), 400);
    let refused = send(&bob, "PATCH", path, json!({ "title": "Mine" })).await.unwrap();
    assert_eq!(refused.status(), 403);

    let note = json!({ "title": "Note", "content": "Something." });
    let file = response_json(make("artifacts/text", note).await.unwrap()).await;
    let folder = response_json(make("folders", json!({ "name": "Kept" })).await.unwrap()).await;
    let both = json!({ "title": "Renamed", "folder_id": folder["id"] });
    let path = format!("/v1/artifacts/{}", file["id"].as_str().unwrap());
    let renamed = send(&ada, "PATCH", path, both).await.unwrap();
    assert_eq!(response_json(renamed).await["title"], "Renamed");
}

/// V0.12.176: files, cards and tasks by id in one request, and only those of the workspace.
#[tokio::test]
async fn a_bulk_read_answers_in_order_and_names_what_is_missing() {
    let app = router(ServerConfig::for_test(temp_data_dir("bulk-read")))
        .await
        .unwrap();
    let (ada, _) = register_account(&app, "bulk-ada@example.com").await;
    let (bob, _) = register_account(&app, "bulk-bob@example.com").await;
    let (here, there) = (create_workspace(&app, &ada).await, create_workspace(&app, &ada).await);
    let task = |workspace: String, title: &'static str| {
        let path = format!("/v1/workspaces/{workspace}/tasks");
        let request = json_request("POST", &path, &ada, json!({ "title": title }));
        let app = app.clone();
        async move { response_json(app.oneshot(request).await.unwrap()).await["id"].clone() }
    };
    let (one, two) = (task(here.clone(), "One").await, task(here.clone(), "Two").await);
    let other = task(there, "Elsewhere").await;
    let path = format!("/v1/workspaces/{here}/bulk-read");
    let read = |who: &str, body: Value| app.clone().oneshot(json_request("POST", &path, who, body));
    let found = read(&ada, json!({ "tasks": [&two, &other, &one, &two], "files": ["gone"] }))
        .await
        .unwrap();
    assert_eq!(found.status(), 200);
    let found = response_json(found).await;
    let ids: Vec<&Value> = found["tasks"]
        .as_array()
        .unwrap()
        .iter()
        .map(|task| &task["id"])
        .collect();
    assert_eq!(ids, [&two, &one]);
    assert_eq!(found["missing"], json!(["gone", other]));
    assert_eq!(read(&bob, json!({ "tasks": [one] })).await.unwrap().status(), 403);
    let many = vec!["x"; 201];
    assert_eq!(read(&ada, json!({ "files": many })).await.unwrap().status(), 400);
}

/// V0.12.178: a program sees how much of the limit is left before it is refused.
#[tokio::test]
async fn a_token_is_told_where_it_stands_with_the_limit() {
    let mut config = ServerConfig::for_test(temp_data_dir("token-limits"));
    config.heavy_quota = crate::Quota::per_minute(2);
    let app = router(config).await.unwrap();
    let (ada, _) = register_account(&app, "limit-ada@example.com").await;
    let workspace_id = create_workspace(&app, &ada).await;
    let body = json!({ "name": "Script", "scope": "read", "expires_in_days": 7 });
    let made = app
        .clone()
        .oneshot(json_request("POST", "/v1/profile/tokens", &ada, body))
        .await
        .unwrap();
    let token = format!("Bearer {}", response_json(made).await["secret"].as_str().unwrap());
    let send = |method: &str, path: &str, who: &str| {
        app.clone().oneshot(json_request(
            method,
            &format!("/v1/workspaces/{workspace_id}/{path}"),
            who,
            json!({}),
        ))
    };
    let left = |response: &axum::response::Response| response.headers().get("ratelimit-remaining").cloned();
    let light = send("GET", "tasks", &token).await.unwrap();
    assert_eq!(left(&light).unwrap(), "2");
    assert_eq!(light.headers()["ratelimit-limit"], "2");
    for expected in ["1", "0"] {
        assert_eq!(
            left(&send("POST", "artifacts/query", &token).await.unwrap()).unwrap(),
            expected
        );
    }
    let refused = send("POST", "artifacts/query", &token).await.unwrap();
    assert_eq!(refused.status(), 429);
    assert_eq!(left(&refused).unwrap(), "0");
    assert!(refused.headers().contains_key("ratelimit-reset"));
    // A browser session has no use for them.
    assert!(left(&send("GET", "tasks", &ada).await.unwrap()).is_none());
}

/// V0.12.184: a route that will go says so, and an administrator sees which token still calls it.
#[tokio::test]
async fn a_deprecated_route_announces_its_end_and_its_callers() {
    let app = router(ServerConfig::for_test(temp_data_dir("deprecations")))
        .await
        .unwrap();
    // The first account administers the server.
    let (root, _) = register_account(&app, "deprecated-root@example.com").await;
    let body = json!({ "name": "Old script", "scope": "read", "expires_in_days": 7 });
    let made = app
        .clone()
        .oneshot(json_request("POST", "/v1/profile/tokens", &root, body))
        .await
        .unwrap();
    let token = format!("Bearer {}", response_json(made).await["secret"].as_str().unwrap());
    let read = |path: &str, who: &str| app.clone().oneshot(auth_request("GET", path, who));
    let answer = read("/v1/profile/tasks", &token).await.unwrap();
    assert_eq!(answer.status(), 200);
    assert_eq!(answer.headers()["deprecation"], "@1798761600");
    assert_eq!(answer.headers()["sunset"], "Thu, 01 Jul 2027 00:00:00 GMT");
    assert_eq!(answer.headers()["link"], "</v1/my-work>; rel=\"successor-version\"");
    let other = read("/v1/profile/tokens", &root).await.unwrap();
    assert!(!other.headers().contains_key("deprecation"));
    let tokens = response_json(read("/v1/system/tokens", &root).await.unwrap()).await;
    assert_eq!(
        tokens["tokens"][0]["deprecated_routes"],
        json!(["GET /v1/profile/tasks"])
    );
}
