//! The lists that answer in pages (V0.12.162 to V0.12.173): each takes a limit, gives the total and refuses nothing it answered before.

use super::*;

#[tokio::test]
async fn every_paged_list_takes_a_limit_and_gives_the_total() {
    let mut config = ServerConfig::for_test(temp_data_dir("paged-lists"));
    config.system_admin_emails = vec!["pages@example.com".to_owned()];
    let app = router(config).await.unwrap();
    let (owner, _) = register_account(&app, "pages@example.com").await;
    let workspace_id = create_workspace(&app, &owner).await;
    let read = |uri: String| app.clone().oneshot(auth_request("GET", &uri, &owner));
    let organizations = response_json(read("/v1/organizations".to_owned()).await.unwrap()).await;
    let organization_id = organizations[0]["id"].as_str().unwrap().to_owned();
    let make = |path: String, body: Value| app.clone().oneshot(json_request("POST", &path, &owner, body));
    let note = json!({ "title": "Note", "content": "Something." });
    let note = make(format!("/v1/workspaces/{workspace_id}/artifacts/text"), note)
        .await
        .unwrap();
    let artifact_id = response_json(note).await["id"].as_str().unwrap().to_owned();
    let task = make(
        format!("/v1/workspaces/{workspace_id}/tasks"),
        json!({ "title": "A task" }),
    )
    .await
    .unwrap();
    let task_id = response_json(task).await["id"].as_str().unwrap().to_owned();
    let paged: &[&str] = &[
        "/v1/workspaces/{workspace_id}/memory-cards",
        "/v1/workspaces/{workspace_id}/projects",
        "/v1/workspaces/{workspace_id}/members",
        "/v1/organizations/{organization_id}/members",
        "/v1/workspaces/{workspace_id}/folders",
        "/v1/artifacts/{artifact_id}/comments",
        "/v1/workspaces/{workspace_id}/publications",
        "/v1/workspaces/{workspace_id}/glossary",
        "/v1/workspaces/{workspace_id}/decisions",
        "/v1/workspaces/{workspace_id}/recurring-tasks",
        "/v1/system/users",
        "/v1/artifacts/{artifact_id}/chunks",
        "/v1/tasks/{task_id}/comments",
        "/v1/workspaces/{workspace_id}/tasks",
        // the next
    ];
    for route in paged {
        let path = route
            .replace("{workspace_id}", &workspace_id)
            .replace("{organization_id}", &organization_id)
            .replace("{artifact_id}", &artifact_id)
            .replace("{task_id}", &task_id);
        for query in ["", "?limit=1", "?limit=1&cursor=zzz"] {
            let listed = read(format!("{path}{query}")).await.unwrap();
            assert_eq!(listed.status(), 200, "{path}{query}");
            assert!(listed.headers().contains_key("x-total-count"), "{path}{query}");
            let entries = response_json(listed).await.as_array().unwrap().len();
            assert!(
                entries <= if query.is_empty() { usize::MAX } else { 1 },
                "{path}{query}"
            );
            assert!(!query.ends_with("zzz") || entries == 0, "{path}{query}");
        }
    }

    // Two folders in two pages.
    let folders = format!("/v1/workspaces/{workspace_id}/folders");
    for name in ["One", "Two"] {
        assert_eq!(
            make(folders.clone(), json!({ "name": name })).await.unwrap().status(),
            201
        );
    }
    let first = read(format!("{folders}?limit=1")).await.unwrap();
    assert_eq!(first.headers()["x-total-count"], "2");
    let next = first.headers()["x-next-cursor"].to_str().unwrap().to_owned();
    let first = response_json(first).await;
    let second = read(format!("{folders}?limit=1&cursor={next}")).await.unwrap();
    assert!(!second.headers().contains_key("x-next-cursor"));
    assert_ne!(response_json(second).await[0]["id"], first[0]["id"]);
}
