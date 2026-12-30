//! The fixes the API test of 2026-12-15 found (V0.11.407 to V0.11.411), held by tests (V0.11.436): a missing id is 404, a
//! member or an outsider creating a workspace is 403, a token limited to some workspaces cannot list an organization's
//! members, and only an `admin` or `system` token reads the System area.

use super::*;

#[tokio::test]
async fn the_api_checks_of_december_answer_as_the_guide_says() {
    let dir = temp_data_dir("api-checks");
    let app = router(ServerConfig::for_test(dir.clone())).await.unwrap();
    // The first account administers the server.
    let (root, _) = register_account(&app, "root@example.com").await;
    let (member, _) = register_account(&app, "member@example.com").await;
    let (outsider, _) = register_account(&app, "outsider@example.com").await;
    let call = |method: &'static str, uri: String, who: String, body: Value| {
        let app = app.clone();
        async move { app.oneshot(json_request(method, &uri, &who, body)).await.unwrap() }
    };
    let workspace = create_workspace(&app, &root).await;
    let organization = response_json(call("GET", "/v1/organizations".into(), root.clone(), Value::Null).await).await[0]
        ["id"]
        .as_str()
        .unwrap()
        .to_owned();
    join(
        &app,
        &root,
        "organizations",
        &organization,
        "member@example.com",
        "member",
    )
    .await;

    // V0.11.407: an id that does not exist is 404, never 500.
    let missing = uuid::Uuid::new_v4();
    for uri in [
        format!("/v1/artifacts/{missing}"),
        format!("/v1/tasks/{missing}"),
        format!("/v1/memory-cards/{missing}"),
    ] {
        assert_eq!(
            call("GET", uri.clone(), root.clone(), Value::Null).await.status(),
            404,
            "{uri}"
        );
    }

    // V0.11.408: a member or an outsider creating a workspace is forbidden, not a bad request.
    for who in [&member, &outsider] {
        let made = call(
            "POST",
            "/v1/workspaces".into(),
            who.clone(),
            json!({"organization_id": organization, "name": "Mine"}),
        )
        .await;
        assert_eq!(made.status(), 403);
    }

    // V0.11.409: a token limited to chosen workspaces reads them but not the organization's members.
    let token = |body: Value| {
        let root = root.clone();
        async move {
            let made = call("POST", "/v1/profile/tokens".into(), root, body).await;
            assert_eq!(made.status(), 201);
            format!("Bearer {}", response_json(made).await["secret"].as_str().unwrap())
        }
    };
    let limited =
        token(json!({"name": "limited", "scope": "read", "expires_in_days": 7, "workspace_ids": [workspace]})).await;
    let members = format!("/v1/organizations/{organization}/members");
    assert_eq!(
        call("GET", members.clone(), limited.clone(), Value::Null)
            .await
            .status(),
        403
    );
    assert_eq!(call("GET", members, root.clone(), Value::Null).await.status(), 200);
    assert_eq!(
        call(
            "GET",
            format!("/v1/workspaces/{workspace}/artifacts"),
            limited,
            Value::Null
        )
        .await
        .status(),
        200
    );

    // V0.11.411: read and write tokens are refused the System area; an admin token and the session read it.
    let read = token(json!({"name": "read", "scope": "read", "expires_in_days": 7})).await;
    let write = token(json!({"name": "write", "scope": "write", "expires_in_days": 7})).await;
    let admin = token(
        json!({"name": "admin", "scope": "admin", "expires_in_days": 7, "current_password": "not-a-real-password"}),
    )
    .await;
    for (who, status) in [(read, 403), (write, 403), (admin, 200), (root.clone(), 200)] {
        assert_eq!(
            call("GET", "/v1/system/overview".into(), who, Value::Null)
                .await
                .status(),
            status
        );
    }
    let _ = std::fs::remove_dir_all(dir);
}
