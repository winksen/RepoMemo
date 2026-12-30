use super::*;

#[tokio::test]
async fn protects_and_serves_shared_evidence_flow() {
    let data_dir = std::env::temp_dir().join(format!("repomemo-server-flow-{}", uuid::Uuid::new_v4()));
    let app = router(ServerConfig::for_test(data_dir.clone())).await.unwrap();
    let response = app
        .clone()
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/v1/auth/register")
                .header("content-type", "application/json")
                .body(Body::from(
                    r#"{"email":"flow@example.com","display_name":"Flow Owner","password":"not-a-real-password"}"#,
                ))
                .unwrap(),
        )
        .await
        .unwrap();
    let registration: Value =
        serde_json::from_slice(&to_bytes(response.into_body(), usize::MAX).await.unwrap()).unwrap();
    let authorization = format!("Bearer {}", registration["access_token"].as_str().unwrap());

    let profile = app
        .clone()
        .oneshot(auth_request("GET", "/v1/profile", &authorization))
        .await
        .unwrap();
    assert_eq!(profile.status(), 200);
    let profile: Value = serde_json::from_slice(&to_bytes(profile.into_body(), usize::MAX).await.unwrap()).unwrap();
    assert_eq!(profile["user"]["display_name"], "Flow Owner");
    assert!(profile["last_connected_at"].is_string());
    assert_eq!(profile["activity_by_day"].as_array().unwrap().len(), 365);

    let renamed_profile = app
        .clone()
        .oneshot(json_request(
            "PUT",
            "/v1/profile",
            &authorization,
            json!({"display_name":"Flow Owner Updated"}),
        ))
        .await
        .unwrap();
    assert_eq!(renamed_profile.status(), 200);

    let changed_password = app
        .clone()
        .oneshot(json_request(
            "POST",
            "/v1/profile/password",
            &authorization,
            json!({"current_password":"not-a-real-password","new_password":"changed-password-123"}),
        ))
        .await
        .unwrap();
    assert_eq!(changed_password.status(), 200);
    let changed_password: Value =
        serde_json::from_slice(&to_bytes(changed_password.into_body(), usize::MAX).await.unwrap()).unwrap();
    // The old token is ended with every other session; this one continues
    // with the fresh session returned by the change.
    let stale_profile = app
        .clone()
        .oneshot(auth_request("GET", "/v1/profile", &authorization))
        .await
        .unwrap();
    assert_eq!(stale_profile.status(), 401);
    let authorization = format!("Bearer {}", changed_password["access_token"].as_str().unwrap());

    let organization = app
        .clone()
        .oneshot(json_request(
            "POST",
            "/v1/organizations",
            &authorization,
            json!({"name":"Flow Team"}),
        ))
        .await
        .unwrap();
    assert_eq!(organization.status(), 201);
    let organization: Value =
        serde_json::from_slice(&to_bytes(organization.into_body(), usize::MAX).await.unwrap()).unwrap();
    let workspace = app
        .clone()
        .oneshot(json_request(
            "POST",
            "/v1/workspaces",
            &authorization,
            json!({"organization_id": organization["id"], "name":"Flow Workspace"}),
        ))
        .await
        .unwrap();
    assert_eq!(workspace.status(), 201);
    let workspace: Value = serde_json::from_slice(&to_bytes(workspace.into_body(), usize::MAX).await.unwrap()).unwrap();
    let workspace_id = workspace["workspace"]["id"].as_str().unwrap();

    let collaborator = app.clone().oneshot(Request::builder().method("POST").uri("/v1/auth/register").header("content-type", "application/json")
        .body(Body::from(r#"{"email":"collaborator@example.com","display_name":"Collaborator","password":"not-a-real-password"}"#)).unwrap()).await.unwrap();
    assert_eq!(collaborator.status(), 201);
    let collaborator: Value =
        serde_json::from_slice(&to_bytes(collaborator.into_body(), usize::MAX).await.unwrap()).unwrap();
    let collaborator_authorization = format!("Bearer {}", collaborator["access_token"].as_str().unwrap());
    join(
        &app,
        &authorization,
        "workspaces",
        workspace_id,
        "collaborator@example.com",
        "member",
    )
    .await;
    let member = app
        .clone()
        .oneshot(json_request(
            "PUT",
            &format!("/v1/workspaces/{workspace_id}/members"),
            &authorization,
            json!({"email":"collaborator@example.com","role":"member"}),
        ))
        .await
        .unwrap();
    assert_eq!(member.status(), 200);
    let member: Value = serde_json::from_slice(&to_bytes(member.into_body(), usize::MAX).await.unwrap()).unwrap();
    assert_eq!(member["role"], "member");
    let members = app
        .clone()
        .oneshot(auth_request(
            "GET",
            &format!("/v1/workspaces/{workspace_id}/members"),
            &authorization,
        ))
        .await
        .unwrap();
    assert_eq!(members.status(), 200);
    let members: Value = serde_json::from_slice(&to_bytes(members.into_body(), usize::MAX).await.unwrap()).unwrap();
    assert_eq!(members.as_array().unwrap().len(), 2);
    for endpoint in [
        format!("/v1/workspaces/{workspace_id}/members"),
        format!("/v1/workspaces/{workspace_id}/activity"),
        format!("/v1/workspaces/{workspace_id}/activity/calendar"),
    ] {
        let response = app
            .clone()
            .oneshot(auth_request("GET", &endpoint, &collaborator_authorization))
            .await
            .unwrap();
        assert_eq!(
            response.status(),
            403,
            "{endpoint} should require workspace admin access"
        );
    }
    let collaborator_overview = app
        .clone()
        .oneshot(auth_request(
            "GET",
            &format!("/v1/workspaces/{workspace_id}/overview"),
            &collaborator_authorization,
        ))
        .await
        .unwrap();
    assert_eq!(collaborator_overview.status(), 200);

    let artifact = app
        .clone()
        .oneshot(json_request(
            "POST",
            &format!("/v1/workspaces/{workspace_id}/artifacts/text"),
            &authorization,
            json!({"title":"Shared fact", "content":"The API owns shared data.", "language":"Markdown"}),
        ))
        .await
        .unwrap();
    assert_eq!(artifact.status(), 201);
    let artifact: Value = serde_json::from_slice(&to_bytes(artifact.into_body(), usize::MAX).await.unwrap()).unwrap();
    let artifact_id = artifact["id"].as_str().unwrap();

    let lifecycle = app
        .clone()
        .oneshot(json_request(
            "PUT",
            &format!("/v1/artifacts/{artifact_id}/lifecycle"),
            &authorization,
            json!({
                "status":"needs_review",
                "owner_user_id":member["user"]["id"],
                "review_note":"Needs a second reviewer before this decision is relied on.",
                "superseded_by_artifact_id":null
            }),
        ))
        .await
        .unwrap();
    assert_eq!(lifecycle.status(), 200);
    let lifecycle: Value = serde_json::from_slice(&to_bytes(lifecycle.into_body(), usize::MAX).await.unwrap()).unwrap();
    assert_eq!(lifecycle["status"], "needs_review");
    assert_eq!(lifecycle["owner"]["id"], member["user"]["id"]);
    let lifecycle_history = app
        .clone()
        .oneshot(auth_request(
            "GET",
            &format!("/v1/artifacts/{artifact_id}/lifecycle/history"),
            &authorization,
        ))
        .await
        .unwrap();
    assert_eq!(lifecycle_history.status(), 200);
    let lifecycle_history: Value =
        serde_json::from_slice(&to_bytes(lifecycle_history.into_body(), usize::MAX).await.unwrap()).unwrap();
    assert_eq!(lifecycle_history.as_array().unwrap().len(), 1);

    let saved_search = app.clone().oneshot(json_request("POST", &format!("/v1/workspaces/{workspace_id}/saved-searches"), &authorization, json!({"name":"Architecture review","query":"shared","artifact_types":["markdown_doc"],"languages":[],"source_ids":[],"result_limit":20}))).await.unwrap();
    assert_eq!(saved_search.status(), 201);
    let saved_search: Value =
        serde_json::from_slice(&to_bytes(saved_search.into_body(), usize::MAX).await.unwrap()).unwrap();
    let saved_search_id = saved_search["id"].as_str().unwrap();
    let saved_searches = app
        .clone()
        .oneshot(auth_request(
            "GET",
            &format!("/v1/workspaces/{workspace_id}/saved-searches"),
            &authorization,
        ))
        .await
        .unwrap();
    assert_eq!(saved_searches.status(), 200);

    let task = app
        .clone()
        .oneshot(json_request(
            "POST",
            &format!("/v1/workspaces/{workspace_id}/tasks"),
            &authorization,
            json!({
                "title":"Review shared API decision",
                "description":"Confirm the evidence and capture follow-up work.",
                "status":"open",
                "priority":"high",
                "assignee_user_id":member["user"]["id"],
                "artifact_id":artifact_id,
                "due_at":null
            }),
        ))
        .await
        .unwrap();
    assert_eq!(task.status(), 201);
    let task: Value = serde_json::from_slice(&to_bytes(task.into_body(), usize::MAX).await.unwrap()).unwrap();
    let task_id = task["id"].as_str().unwrap();
    let checklist_item = app
        .clone()
        .oneshot(json_request(
            "POST",
            &format!("/v1/tasks/{task_id}/checklist"),
            &authorization,
            json!({"body":"Confirm the shared evidence"}),
        ))
        .await
        .unwrap();
    assert_eq!(checklist_item.status(), 201);
    let checklist_item: Value =
        serde_json::from_slice(&to_bytes(checklist_item.into_body(), usize::MAX).await.unwrap()).unwrap();
    let checklist_item_id = checklist_item["id"].as_str().unwrap();
    let completed_item = app
        .clone()
        .oneshot(json_request(
            "PUT",
            &format!("/v1/task-checklist/{checklist_item_id}"),
            &authorization,
            json!({"completed":true}),
        ))
        .await
        .unwrap();
    assert_eq!(completed_item.status(), 200);
    let delete_search = app
        .clone()
        .oneshot(auth_request(
            "DELETE",
            &format!("/v1/saved-searches/{saved_search_id}"),
            &authorization,
        ))
        .await
        .unwrap();
    assert_eq!(delete_search.status(), 204);
    assert_eq!(task["assignee"]["display_name"], "Collaborator");
    let task_notifications = app
        .clone()
        .oneshot(auth_request("GET", "/v1/notifications", &collaborator_authorization))
        .await
        .unwrap();
    assert_eq!(task_notifications.status(), 200);
    let task_notifications: Value =
        serde_json::from_slice(&to_bytes(task_notifications.into_body(), usize::MAX).await.unwrap()).unwrap();
    assert_eq!(task_notifications[0]["notification_type"], "task_assigned");
    let assigned_tasks = app
        .clone()
        .oneshot(auth_request("GET", "/v1/profile/tasks", &collaborator_authorization))
        .await
        .unwrap();
    assert_eq!(assigned_tasks.status(), 200);
    let assigned_tasks: Value =
        serde_json::from_slice(&to_bytes(assigned_tasks.into_body(), usize::MAX).await.unwrap()).unwrap();
    assert_eq!(assigned_tasks.as_array().unwrap().len(), 1);
    let updated_task = app
        .clone()
        .oneshot(json_request(
            "PUT",
            &format!("/v1/tasks/{task_id}"),
            &collaborator_authorization,
            json!({
                "title":"Review shared API decision",
                "description":"Confirmed and documented.",
                "status":"done",
                "priority":"high",
                "assignee_user_id":member["user"]["id"],
                "artifact_id":artifact_id,
                "due_at":null
            }),
        ))
        .await
        .unwrap();
    assert_eq!(updated_task.status(), 200);
    let updated_task: Value =
        serde_json::from_slice(&to_bytes(updated_task.into_body(), usize::MAX).await.unwrap()).unwrap();
    assert_eq!(updated_task["status"], "done");
    assert!(updated_task["completed_at"].is_string());
    let tasks = app
        .clone()
        .oneshot(auth_request(
            "GET",
            &format!("/v1/workspaces/{workspace_id}/tasks"),
            &authorization,
        ))
        .await
        .unwrap();
    assert_eq!(tasks.status(), 200);
    let tasks: Value = serde_json::from_slice(&to_bytes(tasks.into_body(), usize::MAX).await.unwrap()).unwrap();
    assert_eq!(tasks.as_array().unwrap().len(), 1);

    let comment = app
        .clone()
        .oneshot(json_request(
            "POST",
            &format!("/v1/artifacts/{artifact_id}/comments"),
            &collaborator_authorization,
            json!({"body":"@flow@example.com This confirms the server-authoritative decision."}),
        ))
        .await
        .unwrap();
    assert_eq!(comment.status(), 201);
    let comment: Value = serde_json::from_slice(&to_bytes(comment.into_body(), usize::MAX).await.unwrap()).unwrap();
    let comment_id = comment["id"].as_str().unwrap();
    let mention_notifications = app
        .clone()
        .oneshot(auth_request("GET", "/v1/notifications", &authorization))
        .await
        .unwrap();
    assert_eq!(mention_notifications.status(), 200);
    let mention_notifications: Value =
        serde_json::from_slice(&to_bytes(mention_notifications.into_body(), usize::MAX).await.unwrap()).unwrap();
    assert_eq!(mention_notifications[0]["notification_type"], "evidence_mention");
    let mention_notification_id = mention_notifications[0]["id"].as_str().unwrap();
    let marked_notification = app
        .clone()
        .oneshot(auth_request(
            "POST",
            &format!("/v1/notifications/{mention_notification_id}/read"),
            &authorization,
        ))
        .await
        .unwrap();
    assert_eq!(marked_notification.status(), 200);
    let updated_comment = app
        .clone()
        .oneshot(json_request(
            "PUT",
            &format!("/v1/comments/{comment_id}"),
            &collaborator_authorization,
            json!({"body":"Confirmed: the API remains authoritative for shared data."}),
        ))
        .await
        .unwrap();
    assert_eq!(updated_comment.status(), 200);
    let comments = app
        .clone()
        .oneshot(auth_request(
            "GET",
            &format!("/v1/artifacts/{artifact_id}/comments"),
            &authorization,
        ))
        .await
        .unwrap();
    assert_eq!(comments.status(), 200);
    let comments: Value = serde_json::from_slice(&to_bytes(comments.into_body(), usize::MAX).await.unwrap()).unwrap();
    assert_eq!(comments.as_array().unwrap().len(), 1);

    let uploaded = app
        .clone()
        .oneshot(
            Request::builder()
                .method("POST")
                .uri(format!("/v1/workspaces/{workspace_id}/artifacts/upload"))
                .header("authorization", &authorization)
                .header("content-type", "text/x-rust")
                .header("x-repomemo-filename", "upload.rs")
                .body(Body::from("fn shared_upload() {}"))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(uploaded.status(), 201);

    let filtered_artifacts = app
        .clone()
        .oneshot(json_request(
            "POST",
            &format!("/v1/workspaces/{workspace_id}/artifacts/query"),
            &authorization,
            json!({
                "query":"shared fact",
                "artifact_types":["markdown_doc"],
                "languages":["markdown"],
                "source_ids":[]
            }),
        ))
        .await
        .unwrap();
    assert_eq!(filtered_artifacts.status(), 200);
    let filtered_artifacts: Value =
        serde_json::from_slice(&to_bytes(filtered_artifacts.into_body(), usize::MAX).await.unwrap()).unwrap();
    assert_eq!(filtered_artifacts.as_array().unwrap().len(), 1);
    assert_eq!(filtered_artifacts[0]["id"], artifact_id);

    // Notes and uploads are indexed in the background right after storing.
    wait_for_indexed_artifacts(&app, &authorization, workspace_id, 2).await;
    let indexed_only = app
        .clone()
        .oneshot(json_request(
            "POST",
            &format!("/v1/workspaces/{workspace_id}/artifacts/query"),
            &authorization,
            json!({"query":"", "artifact_types":[], "languages":[], "source_ids":[], "indexed":true}),
        ))
        .await
        .unwrap();
    let indexed_only: Value =
        serde_json::from_slice(&to_bytes(indexed_only.into_body(), usize::MAX).await.unwrap()).unwrap();
    assert_eq!(indexed_only.as_array().unwrap().len(), 2);
    let metrics = app
        .clone()
        .oneshot(auth_request(
            "GET",
            &format!("/v1/workspaces/{workspace_id}/metrics"),
            &authorization,
        ))
        .await
        .unwrap();
    assert_eq!(metrics.status(), 200);
    let metrics: Value = serde_json::from_slice(&to_bytes(metrics.into_body(), usize::MAX).await.unwrap()).unwrap();
    assert_eq!(metrics["artifact_count"], 2);
    assert_eq!(metrics["indexed_artifact_count"], 2);
    assert_eq!(metrics["pending_artifact_count"], 0);
    assert_eq!(metrics["member_count"], 2);
    assert_eq!(metrics["completed_task_count"], 1);
    assert_eq!(metrics["comment_count"], 1);
    assert!(metrics["total_artifact_bytes"].as_i64().unwrap() > 0);
    assert!(metrics["indexed_artifact_bytes"].as_i64().unwrap() > 0);
    assert_eq!(metrics["activity_by_day"].as_array().unwrap().len(), 14);
    assert!(!metrics["artifact_bytes_by_type"].as_array().unwrap().is_empty());
    let calendar = app
        .clone()
        .oneshot(auth_request(
            "GET",
            &format!("/v1/workspaces/{workspace_id}/activity/calendar"),
            &authorization,
        ))
        .await
        .unwrap();
    assert_eq!(calendar.status(), 200);
    let calendar: Value = serde_json::from_slice(&to_bytes(calendar.into_body(), usize::MAX).await.unwrap()).unwrap();
    assert_eq!(calendar["activity_by_day"].as_array().unwrap().len(), 365);
    assert!(calendar["total_activity_count"].as_i64().unwrap() > 0);
    let search = app
        .clone()
        .oneshot(json_request(
            "POST",
            &format!("/v1/workspaces/{workspace_id}/search"),
            &authorization,
            json!({"query":"shared data", "artifact_types": [], "languages": [], "source_ids": [], "limit": 20}),
        ))
        .await
        .unwrap();
    assert_eq!(search.status(), 200);
    let search: Value = serde_json::from_slice(&to_bytes(search.into_body(), usize::MAX).await.unwrap()).unwrap();
    assert_eq!(search.as_array().unwrap().len(), 1);
    assert_eq!(search[0]["artifact_id"], artifact_id);
    let retrieval_facets = app
        .clone()
        .oneshot(auth_request(
            "GET",
            &format!("/v1/workspaces/{workspace_id}/retrieval-facets"),
            &authorization,
        ))
        .await
        .unwrap();
    assert_eq!(retrieval_facets.status(), 200);
    let retrieval_facets: Value =
        serde_json::from_slice(&to_bytes(retrieval_facets.into_body(), usize::MAX).await.unwrap()).unwrap();
    // Both the pasted note and the uploaded Rust file were indexed automatically.
    assert_eq!(retrieval_facets["artifact_types"], json!(["code_file", "markdown_doc"]));
    assert_eq!(retrieval_facets["languages"], json!(["Markdown", "Rust"]));
    let memory = app.clone().oneshot(json_request("POST", &format!("/v1/workspaces/{workspace_id}/memory-cards"), &authorization, json!({"title":"Rule", "body_markdown":"Keep shared data on the API.", "source":"Flow", "confidence": null, "citations": []}))).await.unwrap();
    assert_eq!(memory.status(), 201);
    let memory: Value = serde_json::from_slice(&to_bytes(memory.into_body(), usize::MAX).await.unwrap()).unwrap();
    let memory_id = memory["id"].as_str().unwrap();
    let memories = app
        .clone()
        .oneshot(auth_request(
            "GET",
            &format!("/v1/workspaces/{workspace_id}/memory-cards"),
            &authorization,
        ))
        .await
        .unwrap();
    assert_eq!(memories.status(), 200);
    let memories: Value = serde_json::from_slice(&to_bytes(memories.into_body(), usize::MAX).await.unwrap()).unwrap();
    assert_eq!(memories.as_array().unwrap().len(), 1);
    let matching_memories = app
        .clone()
        .oneshot(json_request(
            "POST",
            &format!("/v1/workspaces/{workspace_id}/memory-cards/search"),
            &authorization,
            json!({"query":"shared data"}),
        ))
        .await
        .unwrap();
    assert_eq!(matching_memories.status(), 200);
    let matching_memories: Value =
        serde_json::from_slice(&to_bytes(matching_memories.into_body(), usize::MAX).await.unwrap()).unwrap();
    assert_eq!(matching_memories.as_array().unwrap().len(), 1);
    let memory_detail = app
        .clone()
        .oneshot(auth_request(
            "GET",
            &format!("/v1/memory-cards/{memory_id}"),
            &authorization,
        ))
        .await
        .unwrap();
    assert_eq!(memory_detail.status(), 200);
    let exported = app
        .clone()
        .oneshot(auth_request(
            "GET",
            &format!("/v1/memory-cards/{memory_id}/export"),
            &authorization,
        ))
        .await
        .unwrap();
    assert_eq!(exported.status(), 200);
    let exported = String::from_utf8(to_bytes(exported.into_body(), usize::MAX).await.unwrap().to_vec()).unwrap();
    assert!(exported.contains("Keep shared data on the API."));
    let capabilities = app
        .clone()
        .oneshot(auth_request(
            "GET",
            &format!("/v1/workspaces/{workspace_id}/capabilities"),
            &authorization,
        ))
        .await
        .unwrap();
    assert_eq!(capabilities.status(), 200);
    let capabilities: Value =
        serde_json::from_slice(&to_bytes(capabilities.into_body(), usize::MAX).await.unwrap()).unwrap();
    assert_eq!(capabilities["role"], "owner");
    assert_eq!(capabilities["can_manage_workspace"], true);
    let ai_overview = app
        .clone()
        .oneshot(auth_request(
            "POST",
            &format!("/v1/workspaces/{workspace_id}/ai-overview"),
            &authorization,
        ))
        .await
        .unwrap();
    assert_eq!(ai_overview.status(), 200);
    let ai_overview: Value =
        serde_json::from_slice(&to_bytes(ai_overview.into_body(), usize::MAX).await.unwrap()).unwrap();
    assert_eq!(ai_overview["provider_configured"], false);
    let ask_without_provider = app
        .clone()
        .oneshot(json_request(
            "POST",
            &format!("/v1/workspaces/{workspace_id}/ask"),
            &authorization,
            json!({"question":"What is shared?"}),
        ))
        .await
        .unwrap();
    assert_eq!(ask_without_provider.status(), 400);
    let renamed_artifact = app
        .clone()
        .oneshot(json_request(
            "PUT",
            &format!("/v1/artifacts/{artifact_id}"),
            &authorization,
            json!({"title":"Updated shared fact"}),
        ))
        .await
        .unwrap();
    assert_eq!(renamed_artifact.status(), 200);
    let updated_memory = app
        .clone()
        .oneshot(json_request(
            "PUT",
            &format!("/v1/memory-cards/{memory_id}"),
            &authorization,
            json!({"title":"Updated rule", "body_markdown":"Keep shared data on the API.", "source":"Flow", "confidence":null}),
        ))
        .await
        .unwrap();
    assert_eq!(updated_memory.status(), 200);
    let overview = app
        .clone()
        .oneshot(auth_request(
            "GET",
            &format!("/v1/workspaces/{workspace_id}/overview"),
            &authorization,
        ))
        .await
        .unwrap();
    assert_eq!(overview.status(), 200);
    let activity = app
        .clone()
        .oneshot(auth_request(
            "GET",
            &format!("/v1/workspaces/{workspace_id}/activity"),
            &authorization,
        ))
        .await
        .unwrap();
    assert_eq!(activity.status(), 200);
    let activity: Value = serde_json::from_slice(&to_bytes(activity.into_body(), usize::MAX).await.unwrap()).unwrap();
    let activity = activity.as_array().unwrap();
    assert!(activity.iter().any(|event| event["action"] == "workspace_created"));
    assert!(activity.iter().any(|event| event["action"] == "evidence_stored"));
    assert!(activity.iter().any(|event| event["action"] == "memory_created"));
    let collaborator_id = collaborator["user"]["id"].as_str().unwrap();
    // A file link the collaborator made while they were a member (V0.11.243).
    let link = app
        .clone()
        .oneshot(json_request(
            "POST",
            &format!("/v1/artifacts/{artifact_id}/open-link"),
            &collaborator_authorization,
            json!({}),
        ))
        .await
        .unwrap();
    assert_eq!(link.status(), 200);
    let link: Value = serde_json::from_slice(&to_bytes(link.into_body(), usize::MAX).await.unwrap()).unwrap();
    let link_token = link["token"].as_str().unwrap().to_owned();
    let removed = app
        .clone()
        .oneshot(auth_request(
            "DELETE",
            &format!("/v1/workspaces/{workspace_id}/members/{collaborator_id}"),
            &authorization,
        ))
        .await
        .unwrap();
    assert_eq!(removed.status(), 204);
    let collaborator_overview = app
        .clone()
        .oneshot(auth_request(
            "GET",
            &format!("/v1/workspaces/{workspace_id}/overview"),
            &collaborator_authorization,
        ))
        .await
        .unwrap();
    assert_eq!(collaborator_overview.status(), 403);
    let by_link = app
        .clone()
        .oneshot(
            Request::builder()
                .uri(format!("/v1/shared-files/{link_token}/note.md"))
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(by_link.status(), 401, "the link goes with the membership");
    let renamed_workspace = app
        .clone()
        .oneshot(json_request(
            "PUT",
            &format!("/v1/workspaces/{workspace_id}"),
            &authorization,
            json!({"name":"Renamed Flow Workspace"}),
        ))
        .await
        .unwrap();
    assert_eq!(renamed_workspace.status(), 200);
    let _ = std::fs::remove_dir_all(data_dir);
}

#[tokio::test]
async fn organization_members_inherit_workspace_access_and_roles() {
    let data_dir = std::env::temp_dir().join(format!("repomemo-organization-test-{}", uuid::Uuid::new_v4()));
    let app = router(ServerConfig::for_test(data_dir.clone())).await.unwrap();
    let owner = app
        .clone()
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/v1/auth/register")
                .header("content-type", "application/json")
                .body(Body::from(
                    r#"{"email":"org-owner@example.com","display_name":"Org Owner","password":"not-a-real-password"}"#,
                ))
                .unwrap(),
        )
        .await
        .unwrap();
    let owner: Value = serde_json::from_slice(&to_bytes(owner.into_body(), usize::MAX).await.unwrap()).unwrap();
    let owner_authorization = format!("Bearer {}", owner["access_token"].as_str().unwrap());
    let member = app.clone().oneshot(Request::builder().method("POST").uri("/v1/auth/register").header("content-type", "application/json").body(Body::from(r#"{"email":"org-member@example.com","display_name":"Org Member","password":"not-a-real-password"}"#)).unwrap()).await.unwrap();
    let member: Value = serde_json::from_slice(&to_bytes(member.into_body(), usize::MAX).await.unwrap()).unwrap();
    let member_authorization = format!("Bearer {}", member["access_token"].as_str().unwrap());

    let organization = app
        .clone()
        .oneshot(json_request(
            "POST",
            "/v1/organizations",
            &owner_authorization,
            json!({"name":"Platform"}),
        ))
        .await
        .unwrap();
    let organization: Value =
        serde_json::from_slice(&to_bytes(organization.into_body(), usize::MAX).await.unwrap()).unwrap();
    let organization_id = organization["id"].as_str().unwrap();
    assert_eq!(organization["role"], "owner");
    for workspace_name in ["Core", "Docs"] {
        let workspace = app
            .clone()
            .oneshot(json_request(
                "POST",
                "/v1/workspaces",
                &owner_authorization,
                json!({"organization_id": organization_id, "name": workspace_name}),
            ))
            .await
            .unwrap();
        assert_eq!(workspace.status(), 201);
    }

    join(
        &app,
        &owner_authorization,
        "organizations",
        organization_id,
        "org-member@example.com",
        "admin",
    )
    .await;
    let added = app
        .clone()
        .oneshot(json_request(
            "PUT",
            &format!("/v1/organizations/{organization_id}/members"),
            &owner_authorization,
            json!({"email":"org-member@example.com","role":"admin"}),
        ))
        .await
        .unwrap();
    assert_eq!(added.status(), 200);
    let member_workspaces = app
        .clone()
        .oneshot(auth_request("GET", "/v1/workspaces", &member_authorization))
        .await
        .unwrap();
    assert_eq!(member_workspaces.status(), 200);
    let member_workspaces: Value =
        serde_json::from_slice(&to_bytes(member_workspaces.into_body(), usize::MAX).await.unwrap()).unwrap();
    assert_eq!(member_workspaces.as_array().unwrap().len(), 2);
    assert!(member_workspaces
        .as_array()
        .unwrap()
        .iter()
        .all(|workspace| workspace["role"] == "admin"));

    let renamed = app
        .clone()
        .oneshot(json_request(
            "PUT",
            &format!("/v1/organizations/{organization_id}"),
            &owner_authorization,
            json!({"name":"Platform Engineering"}),
        ))
        .await
        .unwrap();
    assert_eq!(renamed.status(), 200);
    let member_id = member["user"]["id"].as_str().unwrap();
    let removed = app
        .clone()
        .oneshot(auth_request(
            "DELETE",
            &format!("/v1/organizations/{organization_id}/members/{member_id}"),
            &owner_authorization,
        ))
        .await
        .unwrap();
    assert_eq!(removed.status(), 204);
    let member_workspaces = app
        .clone()
        .oneshot(auth_request("GET", "/v1/workspaces", &member_authorization))
        .await
        .unwrap();
    let member_workspaces: Value =
        serde_json::from_slice(&to_bytes(member_workspaces.into_body(), usize::MAX).await.unwrap()).unwrap();
    assert!(member_workspaces.as_array().unwrap().is_empty());
    let _ = std::fs::remove_dir_all(data_dir);
}

#[tokio::test]
async fn folders_nest_to_a_limit_hold_notes_and_images_need_a_vision_provider() {
    let data_dir = std::env::temp_dir().join(format!("repomemo-server-folders-{}", uuid::Uuid::new_v4()));
    let app = router(ServerConfig::for_test(data_dir)).await.unwrap();
    let response = app
        .clone()
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/v1/auth/register")
                .header("content-type", "application/json")
                .body(Body::from(
                    json!({"email": "folders@example.com", "display_name": "Folders", "password": "not-a-real-password"})
                        .to_string(),
                ))
                .unwrap(),
        )
        .await
        .unwrap();
    let body: Value = serde_json::from_slice(&to_bytes(response.into_body(), usize::MAX).await.unwrap()).unwrap();
    let owner = format!("Bearer {}", body["access_token"].as_str().unwrap());
    let organization = app
        .clone()
        .oneshot(json_request(
            "POST",
            "/v1/organizations",
            &owner,
            json!({"name":"Folder Team"}),
        ))
        .await
        .unwrap();
    let organization: Value =
        serde_json::from_slice(&to_bytes(organization.into_body(), usize::MAX).await.unwrap()).unwrap();
    let workspace = app
        .clone()
        .oneshot(json_request(
            "POST",
            "/v1/workspaces",
            &owner,
            json!({"organization_id": organization["id"], "name":"Folder Workspace"}),
        ))
        .await
        .unwrap();
    let workspace: Value = serde_json::from_slice(&to_bytes(workspace.into_body(), usize::MAX).await.unwrap()).unwrap();
    let workspace_id = workspace["workspace"]["id"].as_str().unwrap().to_owned();
    let folders_uri = format!("/v1/workspaces/{workspace_id}/folders");

    // Five levels are allowed, the sixth is refused.
    let mut parent: Option<String> = None;
    let mut deepest = String::new();
    for level in 1..=5 {
        let response = app
            .clone()
            .oneshot(json_request(
                "POST",
                &folders_uri,
                &owner,
                json!({"name": format!("level {level}"), "parent_id": parent}),
            ))
            .await
            .unwrap();
        assert_eq!(response.status(), 201, "level {level}");
        let folder: Value = serde_json::from_slice(&to_bytes(response.into_body(), usize::MAX).await.unwrap()).unwrap();
        deepest = folder["id"].as_str().unwrap().to_owned();
        parent = Some(deepest.clone());
    }
    let too_deep = app
        .clone()
        .oneshot(json_request(
            "POST",
            &folders_uri,
            &owner,
            json!({"name": "level 6", "parent_id": deepest}),
        ))
        .await
        .unwrap();
    assert_eq!(too_deep.status(), 400);

    // A note can be filed in a folder and is reported with it.
    let note = app
        .clone()
        .oneshot(json_request(
            "POST",
            &format!("/v1/workspaces/{workspace_id}/artifacts/text"),
            &owner,
            json!({"title": "Filed note", "content": "# Hello", "language": "Note", "folder_id": deepest}),
        ))
        .await
        .unwrap();
    assert_eq!(note.status(), 201);
    let note: Value = serde_json::from_slice(&to_bytes(note.into_body(), usize::MAX).await.unwrap()).unwrap();
    assert_eq!(note["folder_id"], json!(deepest));
    assert_eq!(note["artifact_type"], "note");
    assert!(note["path"].as_str().unwrap().ends_with(".note"));

    // Renaming, moving a file out, and deleting a folder with everything in it.
    let note_id = note["id"].as_str().unwrap().to_owned();
    let renamed = app
        .clone()
        .oneshot(json_request(
            "PATCH",
            &format!("{folders_uri}/{deepest}"),
            &owner,
            json!({"name": "Renamed"}),
        ))
        .await
        .unwrap();
    assert_eq!(renamed.status(), 200);
    let moved = app
        .clone()
        .oneshot(json_request(
            "PUT",
            &format!("/v1/artifacts/{note_id}/folder"),
            &owner,
            json!({"folder_id": null}),
        ))
        .await
        .unwrap();
    assert_eq!(moved.status(), 200);
    let moved: Value = serde_json::from_slice(&to_bytes(moved.into_body(), usize::MAX).await.unwrap()).unwrap();
    assert!(moved["folder_id"].is_null());
    let back_in = app
        .clone()
        .oneshot(json_request(
            "PUT",
            &format!("/v1/artifacts/{note_id}/folder"),
            &owner,
            json!({"folder_id": deepest}),
        ))
        .await
        .unwrap();
    assert_eq!(back_in.status(), 200);
    let folders = app
        .clone()
        .oneshot(json_request("GET", &folders_uri, &owner, json!(null)))
        .await
        .unwrap();
    let folders: Value = serde_json::from_slice(&to_bytes(folders.into_body(), usize::MAX).await.unwrap()).unwrap();
    let top = folders
        .as_array()
        .unwrap()
        .iter()
        .find(|folder| folder["parent_id"].is_null())
        .unwrap()["id"]
        .as_str()
        .unwrap()
        .to_owned();
    let deleted = app
        .clone()
        .oneshot(json_request(
            "DELETE",
            &format!("{folders_uri}/{top}"),
            &owner,
            json!(null),
        ))
        .await
        .unwrap();
    assert_eq!(deleted.status(), 204);
    let remaining = app
        .clone()
        .oneshot(json_request("GET", &folders_uri, &owner, json!(null)))
        .await
        .unwrap();
    let remaining: Value = serde_json::from_slice(&to_bytes(remaining.into_body(), usize::MAX).await.unwrap()).unwrap();
    assert!(remaining.as_array().unwrap().is_empty());
    let note_gone = app
        .clone()
        .oneshot(json_request(
            "GET",
            &format!("/v1/artifacts/{note_id}"),
            &owner,
            json!(null),
        ))
        .await
        .unwrap();
    assert_ne!(note_gone.status(), 200);

    // An image is accepted with no AI provider (V0.6.21): it is stored, and findable by its name.
    let image = app
        .clone()
        .oneshot(
            Request::builder()
                .method("POST")
                .uri(format!("/v1/workspaces/{workspace_id}/artifacts/upload"))
                .header("authorization", &owner)
                .header("x-repomemo-filename", "diagram.png")
                .header("content-type", "image/png")
                .body(Body::from(vec![1_u8, 2, 3]))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(image.status(), 201);
    let image = response_json(image).await;
    assert_eq!(image["artifact_type"], "image");
    let image_id = image["id"].as_str().unwrap().to_owned();
    // Indexing runs in the background; wait for the image's own passage.
    let mut detail = Value::Null;
    for _ in 0..100 {
        detail = response_json(
            app.clone()
                .oneshot(auth_request("GET", &format!("/v1/artifacts/{image_id}"), &owner))
                .await
                .unwrap(),
        )
        .await;
        if !detail["chunks"].as_array().is_none_or(Vec::is_empty) {
            break;
        }
        tokio::time::sleep(std::time::Duration::from_millis(100)).await;
    }
    let chunks = detail["chunks"].as_array().unwrap();
    assert_eq!(chunks.len(), 1, "{detail}");
    assert_eq!(chunks[0]["heading_path"], "Image details");
    assert!(chunks[0]["text"].as_str().unwrap().contains("diagram.png"));
}

#[tokio::test]
async fn uploads_accept_percent_encoded_file_names() {
    let data_dir = temp_data_dir("upload-names");
    let app = router(ServerConfig::for_test(data_dir.clone())).await.unwrap();
    let (owner, _) = register_account(&app, "names@example.com").await;
    let workspace_id = create_workspace(&app, &owner).await;
    let upload = |name: &str| {
        Request::builder()
            .method("POST")
            .uri(format!("/v1/workspaces/{workspace_id}/artifacts/upload"))
            .header("authorization", &owner)
            .header("content-type", "text/markdown")
            .header("x-repomemo-filename", name)
            .body(Body::from("# Notes\nContent."))
            .unwrap()
    };
    let encoded = app
        .clone()
        .oneshot(upload("R%C3%A9sum%C3%A9%20%25%20notes.md"))
        .await
        .unwrap();
    assert_eq!(encoded.status(), 201);
    assert_eq!(response_json(encoded).await["title"], "Résumé % notes.md");
    let plain = app.clone().oneshot(upload("plain.md")).await.unwrap();
    assert_eq!(response_json(plain).await["title"], "plain.md");
    let too_long = app
        .clone()
        .oneshot(upload(&format!("{}.md", "a".repeat(300))))
        .await
        .unwrap();
    assert_eq!(too_long.status(), 400);
    let _ = std::fs::remove_dir_all(data_dir);
}

#[tokio::test]
async fn workspace_members_stay_in_their_workspace() {
    let data_dir = temp_data_dir("workspace-guests");
    let app = router(ServerConfig::for_test(data_dir.clone())).await.unwrap();
    let send = |method: &'static str, uri: String, who: &str, body: Value| {
        let app = app.clone();
        let request = json_request(method, &uri, who, body);
        async move { app.oneshot(request).await.unwrap() }
    };
    let get = |uri: String, who: &str| {
        let app = app.clone();
        let request = auth_request("GET", &uri, who);
        async move { app.oneshot(request).await.unwrap() }
    };
    let (_, _) = register_account(&app, "server-admin@example.com").await;
    // Not the first account, so no system administrator's wildcard.
    let (owner, _) = register_account(&app, "team-owner@example.com").await;
    let (guest, _) = register_account(&app, "contractor@example.com").await;
    let core = create_workspace(&app, &owner).await;
    let organization_id = response_json(get("/v1/organizations".to_owned(), &owner).await).await[0]["id"]
        .as_str()
        .unwrap()
        .to_owned();
    let sibling = response_json(
        send(
            "POST",
            "/v1/workspaces".to_owned(),
            &owner,
            json!({"organization_id": organization_id, "name": "Finance"}),
        )
        .await,
    )
    .await["workspace"]["id"]
        .as_str()
        .unwrap()
        .to_owned();

    // A viewer of one workspace gets that workspace only.
    join(&app, &owner, "workspaces", &core, "contractor@example.com", "viewer").await;
    let added = send(
        "PUT",
        format!("/v1/workspaces/{core}/members"),
        &owner,
        json!({"email": "contractor@example.com", "role": "viewer"}),
    )
    .await;
    assert_eq!(added.status(), 200);
    let workspaces = response_json(get("/v1/workspaces".to_owned(), &guest).await).await;
    assert_eq!(workspaces.as_array().unwrap().len(), 1, "{workspaces}");
    assert_eq!(workspaces[0]["role"], "viewer");
    assert_eq!(
        get(format!("/v1/workspaces/{sibling}/overview"), &guest).await.status(),
        403,
        "no role in the sibling workspace"
    );
    assert_eq!(
        send(
            "POST",
            format!("/v1/workspaces/{sibling}/artifacts/text"),
            &guest,
            json!({"title": "x", "content": "y"})
        )
        .await
        .status(),
        403
    );

    // The organization is listed as a guest, without its members or administration.
    let organizations = response_json(get("/v1/organizations".to_owned(), &guest).await).await;
    assert_eq!(organizations.as_array().unwrap().len(), 1);
    assert_eq!(organizations[0]["guest"], true);
    assert_eq!(
        get(format!("/v1/organizations/{organization_id}/members"), &guest)
            .await
            .status(),
        403
    );
    let members = response_json(get(format!("/v1/organizations/{organization_id}/members"), &owner).await).await;
    assert!(
        members
            .as_array()
            .unwrap()
            .iter()
            .all(|member| member["user"]["email"] != "contractor@example.com"),
        "{members}"
    );

    // Workspaces created later are not opened to them either.
    let later = response_json(
        send(
            "POST",
            "/v1/workspaces".to_owned(),
            &owner,
            json!({"organization_id": organization_id, "name": "Later"}),
        )
        .await,
    )
    .await["workspace"]["id"]
        .as_str()
        .unwrap()
        .to_owned();
    assert_eq!(
        get(format!("/v1/workspaces/{later}/overview"), &guest).await.status(),
        403
    );

    // Organization membership still flows to every workspace, and the guest flag goes.
    join(
        &app,
        &owner,
        "organizations",
        &organization_id,
        "contractor@example.com",
        "member",
    )
    .await;
    assert_eq!(
        response_json(get("/v1/workspaces".to_owned(), &guest).await)
            .await
            .as_array()
            .unwrap()
            .len(),
        3
    );
    assert_eq!(
        response_json(get("/v1/organizations".to_owned(), &guest).await).await[0]["guest"],
        false
    );
    let _ = std::fs::remove_dir_all(data_dir);
}

#[tokio::test]
async fn owners_authors_and_served_types_hold() {
    let data_dir = temp_data_dir("second-pass");
    let app = router(ServerConfig::for_test(data_dir.clone())).await.unwrap();
    let send = |method: &'static str, uri: String, who: &str, body: Value| {
        let app = app.clone();
        let request = json_request(method, &uri, who, body);
        async move { app.oneshot(request).await.unwrap() }
    };
    let (admin, _) = register_account(&app, "first-admin@example.com").await;
    let (owner, _) = register_account(&app, "ws-owner@example.com").await;
    let (writer, _) = register_account(&app, "ws-writer@example.com").await;
    let workspace_id = create_workspace(&app, &owner).await;
    join(
        &app,
        &owner,
        "workspaces",
        &workspace_id,
        "ws-writer@example.com",
        "member",
    )
    .await;
    assert_eq!(
        send(
            "PUT",
            format!("/v1/workspaces/{workspace_id}/members"),
            &owner,
            json!({"email": "ws-writer@example.com", "role": "member"})
        )
        .await
        .status(),
        200
    );

    // The owner keeps the owner role, even against their own request.
    let demoted = send(
        "PUT",
        format!("/v1/workspaces/{workspace_id}/members"),
        &owner,
        json!({"email": "ws-owner@example.com", "role": "member"}),
    )
    .await;
    assert_eq!(demoted.status(), 400, "a workspace cannot lose its owner");
    let organization_id = response_json(
        app.clone()
            .oneshot(auth_request("GET", "/v1/organizations", &owner))
            .await
            .unwrap(),
    )
    .await[0]["id"]
        .as_str()
        .unwrap()
        .to_owned();
    assert_eq!(
        send(
            "PUT",
            format!("/v1/organizations/{organization_id}/members"),
            &owner,
            json!({"email": "ws-owner@example.com", "role": "member"})
        )
        .await
        .status(),
        400,
        "nor an organization"
    );

    // A writer's comment and task stop being theirs to change once they are a viewer.
    let artifact = response_json(
        send(
            "POST",
            format!("/v1/workspaces/{workspace_id}/artifacts/text"),
            &writer,
            json!({"title": "Notes", "content": "Plain text"}),
        )
        .await,
    )
    .await;
    let artifact_id = artifact["id"].as_str().unwrap().to_owned();
    let comment = response_json(
        send(
            "POST",
            format!("/v1/artifacts/{artifact_id}/comments"),
            &writer,
            json!({"body": "Mine"}),
        )
        .await,
    )
    .await;
    let comment_id = comment["id"].as_str().unwrap().to_owned();
    let search = response_json(send("POST", format!("/v1/workspaces/{workspace_id}/saved-searches"), &owner, json!({"name": "Owner's", "query": "plain", "artifact_types": [], "languages": [], "source_ids": [], "result_limit": 20})).await).await;
    let search_id = search["id"].as_str().unwrap().to_owned();
    assert_eq!(search["shared"], false);
    let private = response_json(
        send(
            "GET",
            format!("/v1/workspaces/{workspace_id}/saved-searches"),
            &writer,
            json!({}),
        )
        .await,
    )
    .await;
    assert!(private.as_array().unwrap().is_empty());
    assert_eq!(
        send(
            "PUT",
            format!("/v1/saved-searches/{search_id}/sharing"),
            &writer,
            json!({"shared": true})
        )
        .await
        .status(),
        403,
    );
    let shared = response_json(
        send(
            "PUT",
            format!("/v1/saved-searches/{search_id}/sharing"),
            &owner,
            json!({"shared": true}),
        )
        .await,
    )
    .await;
    assert_eq!(shared["shared"], true);
    let visible = response_json(
        send(
            "GET",
            format!("/v1/workspaces/{workspace_id}/saved-searches"),
            &writer,
            json!({}),
        )
        .await,
    )
    .await;
    assert_eq!(visible[0]["id"], search_id);
    assert_eq!(
        send(
            "POST",
            format!("/v1/workspaces/{workspace_id}/search"),
            &writer,
            json!({"query": "plain"})
        )
        .await
        .status(),
        200
    );
    assert_eq!(
        send("DELETE", format!("/v1/saved-searches/{search_id}"), &writer, json!({}))
            .await
            .status(),
        403,
        "someone else's saved search"
    );
    assert_eq!(
        send(
            "POST",
            format!("/v1/workspaces/{workspace_id}/index"),
            &writer,
            json!({})
        )
        .await
        .status(),
        403,
        "a workspace-wide re-index inside the request is for administrators"
    );
    assert_eq!(
        send(
            "PUT",
            format!("/v1/workspaces/{workspace_id}/members"),
            &owner,
            json!({"email": "ws-writer@example.com", "role": "viewer"})
        )
        .await
        .status(),
        200
    );
    assert_eq!(
        send(
            "PUT",
            format!("/v1/comments/{comment_id}"),
            &writer,
            json!({"body": "Changed"})
        )
        .await
        .status(),
        403,
        "viewers change nothing, their old comments included"
    );
    assert_eq!(
        send("DELETE", format!("/v1/comments/{comment_id}"), &writer, json!({}))
            .await
            .status(),
        403
    );
    assert_eq!(
        send("DELETE", format!("/v1/saved-searches/{search_id}"), &owner, json!({}))
            .await
            .status(),
        204
    );

    // Served types come from the file name, whatever the uploader claimed.
    let uploaded = app
        .clone()
        .oneshot(
            Request::builder()
                .method("POST")
                .uri(format!("/v1/workspaces/{workspace_id}/artifacts/upload"))
                .header("authorization", &owner)
                .header("content-type", "text/html")
                .header("x-repomemo-filename", "page.html")
                .body(Body::from("<script>alert(1)</script>"))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(uploaded.status(), 201);
    let page_id = response_json(uploaded).await["id"].as_str().unwrap().to_owned();
    let file = app
        .clone()
        .oneshot(auth_request("GET", &format!("/v1/artifacts/{page_id}/file"), &owner))
        .await
        .unwrap();
    assert_eq!(file.headers()["content-type"], "text/plain; charset=utf-8");
    assert!(file.headers()["content-disposition"]
        .to_str()
        .unwrap()
        .starts_with("attachment"));

    // Run-time settings need a signed-in session, not a token.
    let token = response_json(
        send(
            "POST",
            "/v1/profile/tokens".to_owned(),
            &admin,
            json!({"name": "Ops", "scope": "write", "expires_in_days": 7}),
        )
        .await,
    )
    .await;
    let token = format!("Bearer {}", token["secret"].as_str().unwrap());
    assert_eq!(
        send(
            "PUT",
            "/v1/system/settings".to_owned(),
            &token,
            json!({"values": {"allow_registration": false}})
        )
        .await
        .status(),
        403
    );
    assert_eq!(
        send(
            "DELETE",
            "/v1/system/settings/allow_registration".to_owned(),
            &token,
            json!({})
        )
        .await
        .status(),
        403
    );
    assert_eq!(
        send(
            "POST",
            "/v1/system/console".to_owned(),
            &token,
            json!({"command": "settings set allow_registration false --yes"})
        )
        .await
        .status(),
        403
    );
    assert_eq!(
        send(
            "POST",
            "/v1/system/console".to_owned(),
            &token,
            json!({"command": "settings set allow_registration false"})
        )
        .await
        .status(),
        403,
        "a read-and-write token reaches nothing of the System area, dry runs included (V0.11.411)"
    );
    assert_eq!(
        send(
            "POST",
            "/v1/system/console".to_owned(),
            &admin,
            json!({"command": "settings set allow_registration false --yes"})
        )
        .await
        .status(),
        200,
        "a signed-in console may"
    );

    let _ = std::fs::remove_dir_all(data_dir);
}

#[tokio::test]
async fn event_streams_end_when_the_member_is_removed() {
    let data_dir = temp_data_dir("event-access");
    let app = router(ServerConfig::for_test(data_dir.clone())).await.unwrap();
    let (owner, _) = register_account(&app, "stream-owner@example.com").await;
    let (member, registration) = register_account(&app, "stream-member@example.com").await;
    let member_id = registration["user"]["id"].as_str().unwrap().to_owned();
    let workspace_id = create_workspace(&app, &owner).await;
    join(
        &app,
        &owner,
        "workspaces",
        &workspace_id,
        "stream-member@example.com",
        "member",
    )
    .await;
    let added = app
        .clone()
        .oneshot(json_request(
            "PUT",
            &format!("/v1/workspaces/{workspace_id}/members"),
            &owner,
            json!({"email": "stream-member@example.com", "role": "member"}),
        ))
        .await
        .unwrap();
    assert_eq!(added.status(), 200);

    let stream = app
        .clone()
        .oneshot(auth_request(
            "GET",
            &format!("/v1/workspaces/{workspace_id}/events"),
            &member,
        ))
        .await
        .unwrap();
    assert_eq!(stream.status(), 200);
    let removed = app
        .clone()
        .oneshot(auth_request(
            "DELETE",
            &format!("/v1/workspaces/{workspace_id}/members/{member_id}"),
            &owner,
        ))
        .await
        .unwrap();
    assert_eq!(removed.status(), 204);
    let ended = tokio::time::timeout(
        std::time::Duration::from_secs(10),
        to_bytes(stream.into_body(), usize::MAX),
    )
    .await;
    assert!(ended.is_ok(), "the stream should close once the member is removed");
    for path in [
        format!("/v1/workspaces/{workspace_id}/artifacts"),
        format!("/v1/workspaces/{workspace_id}/events"),
    ] {
        assert_eq!(
            app.clone()
                .oneshot(auth_request("GET", &path, &member))
                .await
                .unwrap()
                .status(),
            403,
            "a removed member cannot read or reconnect: {path}"
        );
    }
    let audited = response_json(
        app.clone()
            .oneshot(auth_request("GET", "/v1/system/audit", &owner))
            .await
            .unwrap(),
    )
    .await;
    assert!(audited
        .as_array()
        .is_some_and(
            |events| events.iter().any(|event| event["action"] == "workspace_read_denied"
                && event["detail"]
                    .as_str()
                    .is_some_and(|detail| detail.contains(&workspace_id)))
        ));
    let _ = std::fs::remove_dir_all(data_dir);
}

#[tokio::test]
async fn mention_suggestions_are_the_workspaces_members_for_people_who_can_comment() {
    let data_dir = temp_data_dir("mention-suggestions");
    let app = router(ServerConfig::for_test(data_dir.clone())).await.unwrap();
    let (_, _) = register_account(&app, "mentions-admin@example.com").await;
    let (owner, _) = register_account(&app, "mentions-owner@example.com").await;
    let (writer, _) = register_account(&app, "mentions-ada@example.com").await;
    let (viewer, _) = register_account(&app, "mentions-grace@example.com").await;
    let (outsider, _) = register_account(&app, "mentions-eve@example.com").await;
    let workspace_id = create_workspace(&app, &owner).await;
    join(
        &app,
        &owner,
        "workspaces",
        &workspace_id,
        "mentions-ada@example.com",
        "member",
    )
    .await;
    join(
        &app,
        &owner,
        "workspaces",
        &workspace_id,
        "mentions-grace@example.com",
        "viewer",
    )
    .await;
    let suggest = |who: &str, query: &str| {
        let app = app.clone();
        let request = auth_request(
            "GET",
            &format!("/v1/workspaces/{workspace_id}/mention-suggestions?q={query}"),
            who,
        );
        async move { app.oneshot(request).await.unwrap() }
    };
    let emails = |found: &Value| {
        let mut emails = found
            .as_array()
            .unwrap()
            .iter()
            .map(|user| user["email"].as_str().unwrap().to_owned())
            .collect::<Vec<_>>();
        emails.sort();
        emails
    };

    // A writer is offered the other members, not themselves and not strangers.
    let all = response_json(suggest(&writer, "").await).await;
    assert_eq!(
        emails(&all),
        ["mentions-grace@example.com", "mentions-owner@example.com"]
    );
    let typed = response_json(suggest(&writer, "gra").await).await;
    assert_eq!(emails(&typed), ["mentions-grace@example.com"]);
    let by_address = response_json(suggest(&owner, "mentions-ad").await).await;
    assert_eq!(emails(&by_address), ["mentions-ada@example.com"]);
    assert!(response_json(suggest(&owner, "eve").await)
        .await
        .as_array()
        .unwrap()
        .is_empty());

    // Viewers cannot comment, so they are not offered anyone; outsiders see nothing of the workspace.
    assert_eq!(suggest(&viewer, "").await.status(), 403);
    assert_eq!(suggest(&outsider, "").await.status(), 403);
    let _ = std::fs::remove_dir_all(data_dir);
}

#[tokio::test]
async fn a_workspace_exports_as_an_archive_that_holds_everything_it_has() {
    let data_dir = temp_data_dir("workspace-export");
    let app = router(ServerConfig::for_test(data_dir.clone())).await.unwrap();
    let send = |method: &'static str, uri: String, who: &str, body: Value| {
        let app = app.clone();
        let request = json_request(method, &uri, who, body);
        async move { app.oneshot(request).await.unwrap() }
    };
    let (_, _) = register_account(&app, "export-admin@example.com").await;
    let (owner, _) = register_account(&app, "export-owner@example.com").await;
    let (writer, _) = register_account(&app, "export-ada@example.com").await;
    let (viewer, _) = register_account(&app, "export-grace@example.com").await;
    let (outsider, _) = register_account(&app, "export-eve@example.com").await;
    let workspace_id = create_workspace(&app, &owner).await;
    for (email, role) in [
        ("export-ada@example.com", "member"),
        ("export-grace@example.com", "viewer"),
    ] {
        join(&app, &owner, "workspaces", &workspace_id, email, role).await;
    }

    // A folder, three files (two with the same text), a memory card citing a
    // passage and a whole file, a lifecycle change, a task and a comment.
    let folder = response_json(
        send(
            "POST",
            format!("/v1/workspaces/{workspace_id}/folders"),
            &owner,
            json!({"name": "Policies", "parent_id": null}),
        )
        .await,
    )
    .await;
    let folder_id = folder["id"].as_str().unwrap().to_owned();
    let mut ids = Vec::new();
    for (title, content) in [
        ("Refund policy", "Refunds are issued within fourteen days of purchase."),
        ("Shipping notes", "Parcels leave the warehouse every weekday."),
        (
            "Refund policy copy",
            "Refunds are issued within fourteen days of purchase.",
        ),
    ] {
        let created = send(
            "POST",
            format!("/v1/workspaces/{workspace_id}/artifacts/text"),
            &owner,
            json!({"title": title, "content": content}),
        )
        .await;
        ids.push(response_json(created).await["id"].as_str().unwrap().to_owned());
    }
    wait_for_indexed_artifacts(&app, &owner, &workspace_id, 3).await;
    let moved = send(
        "POST",
        format!("/v1/workspaces/{workspace_id}/artifacts/bulk"),
        &owner,
        json!({"action": "move", "artifact_ids": [ids[0], ids[1]], "folder_id": folder_id}),
    )
    .await;
    assert_eq!(moved.status(), 200);
    let hits = response_json(
        send(
            "POST",
            format!("/v1/workspaces/{workspace_id}/search"),
            &owner,
            json!({"query": "parcels"}),
        )
        .await,
    )
    .await;
    let chunk_id = hits[0]["chunk_id"].as_str().unwrap().to_owned();
    let card = send(
        "POST",
        format!("/v1/workspaces/{workspace_id}/memory-cards"),
        &owner,
        json!({
            "title": "Dispatch rhythm", "body_markdown": "Parcels leave every weekday.", "source": "test",
            "citations": [
                {"artifact_id": ids[1], "chunk_id": chunk_id, "title": "Shipping notes", "path": "x", "start_line": null, "end_line": null, "confidence": null},
                {"artifact_id": ids[0], "chunk_id": null, "title": "Refund policy", "path": "x", "start_line": null, "end_line": null, "confidence": null},
            ],
        }),
    )
    .await;
    assert_eq!(card.status(), 201);
    assert_eq!(
        send(
            "PUT",
            format!("/v1/artifacts/{}/lifecycle", ids[2]),
            &owner,
            json!({"status": "outdated", "review_note": "A copy."}),
        )
        .await
        .status(),
        200
    );
    let task = send(
        "POST",
        format!("/v1/workspaces/{workspace_id}/tasks"),
        &owner,
        json!({"title": "Check the policy", "status": "open", "priority": "high", "artifact_id": ids[0]}),
    )
    .await;
    assert_eq!(task.status(), 201);
    let task_id = response_json(task).await["id"].as_str().unwrap().to_owned();
    assert_eq!(
        send(
            "POST",
            format!("/v1/tasks/{task_id}/checklist"),
            &owner,
            json!({"body": "Read it twice"}),
        )
        .await
        .status(),
        201
    );
    assert_eq!(
        send(
            "POST",
            format!("/v1/artifacts/{}/comments", ids[0]),
            &writer,
            json!({"body": "Looks right to me."}),
        )
        .await
        .status(),
        201
    );

    // Only owners and administrators export.
    let export_uri = format!("/v1/workspaces/{workspace_id}/export");
    for who in [&writer, &viewer, &outsider] {
        let denied = app
            .clone()
            .oneshot(auth_request("GET", &export_uri, who))
            .await
            .unwrap();
        assert_eq!(denied.status(), 403);
    }

    let response = app
        .clone()
        .oneshot(auth_request("GET", &export_uri, &owner))
        .await
        .unwrap();
    assert_eq!(response.status(), 200);
    assert_eq!(response.headers()["content-type"], "application/gzip");
    let disposition = response.headers()["content-disposition"].to_str().unwrap().to_owned();
    assert!(
        disposition.contains("repomemo-workspace-") && disposition.ends_with(".tar.gz\""),
        "{disposition}"
    );
    let bytes = to_bytes(response.into_body(), usize::MAX).await.unwrap();
    let entries: std::collections::HashMap<String, Vec<u8>> =
        repomemo_api::read_archive_entries(bytes.as_ref(), 1 << 26)
            .unwrap()
            .into_iter()
            .collect();

    let manifest: Value = serde_json::from_slice(&entries["manifest.json"]).unwrap();
    assert_eq!(manifest["format"], "repomemo-workspace-archive");
    assert_eq!(manifest["format_version"], 5);
    let counts = &manifest["counts"];
    assert_eq!(counts["artifacts"], 3);
    assert_eq!(counts["blobs"], 2, "two files share their text, so one stored file");
    assert_eq!(counts["folders"], 1);
    assert_eq!(counts["memory_cards"], 1);
    assert_eq!(counts["citations"], 2);
    assert_eq!(counts["tasks"], 1);
    assert_eq!(counts["checklist_items"], 1);
    assert_eq!(counts["comments"], 1);
    assert_eq!(counts["lifecycle_events"], 1);
    // Every stored file is there under its hash, and the data matches its checksum.
    assert_eq!(entries.len(), 2 + 2);
    for blob in manifest["blobs"].as_array().unwrap() {
        let hash = blob["hash"].as_str().unwrap();
        let bytes = &entries[&format!("blobs/{hash}")];
        assert_eq!(repomemo_storage::StorageEngine::content_hash(bytes), hash);
        assert_eq!(bytes.len() as u64, blob["size_bytes"].as_u64().unwrap());
    }
    let data_bytes = &entries["workspace.json"];
    assert_eq!(
        repomemo_storage::StorageEngine::content_hash(data_bytes),
        manifest["data_sha256"].as_str().unwrap()
    );

    let data: Value = serde_json::from_slice(data_bytes).unwrap();
    assert_eq!(data["workspace"]["name"], "Workspace");
    let artifacts = data["artifacts"].as_array().unwrap();
    assert_eq!(artifacts.len(), 3);
    let in_folder = artifacts
        .iter()
        .filter(|artifact| artifact["folder_id"] == folder_id)
        .count();
    assert_eq!(in_folder, 2);
    assert_eq!(data["folders"][0]["name"], "Policies");
    let outdated = data["lifecycle"]
        .as_array()
        .unwrap()
        .iter()
        .find(|entry| entry["artifact_id"] == ids[2])
        .expect("the changed file has its lifecycle");
    assert_eq!(outdated["status"], "outdated");
    assert_eq!(outdated["review_note"], "A copy.");
    assert_eq!(outdated["events"].as_array().unwrap().len(), 1);
    assert_eq!(outdated["events"][0]["actor"]["email"], "export-owner@example.com");

    let citations = data["memory_cards"][0]["citations"].as_array().unwrap();
    let passage = citations.iter().find(|citation| !citation["chunk"].is_null()).unwrap();
    assert_eq!(passage["artifact_id"], ids[1]);
    assert!(passage["chunk"]["content_hash"].as_str().unwrap().len() >= 32);
    let whole_file = citations.iter().find(|citation| citation["chunk"].is_null()).unwrap();
    assert_eq!(whole_file["artifact_id"], ids[0]);

    assert_eq!(data["tasks"][0]["title"], "Check the policy");
    assert_eq!(data["tasks"][0]["created_by"]["email"], "export-owner@example.com");
    assert_eq!(data["tasks"][0]["artifact_id"], ids[0]);
    assert_eq!(data["tasks"][0]["checklist"][0]["body"], "Read it twice");
    assert_eq!(data["comments"][0]["author"]["email"], "export-ada@example.com");
    assert_eq!(data["comments"][0]["body"], "Looks right to me.");
    // No account id of this server is in the archive.
    assert!(!String::from_utf8_lossy(data_bytes).contains("user_id"));

    // The export leaves a line in the workspace's activity.
    let activity = response_json(
        app.clone()
            .oneshot(auth_request(
                "GET",
                &format!("/v1/workspaces/{workspace_id}/activity"),
                &owner,
            ))
            .await
            .unwrap(),
    )
    .await;
    assert!(activity
        .as_array()
        .unwrap()
        .iter()
        .any(|event| event["action"] == "workspace_exported"));
    let _ = std::fs::remove_dir_all(data_dir);
}

#[tokio::test]
async fn an_archive_imports_into_a_new_workspace_after_a_dry_run_that_writes_nothing() {
    let data_dir = temp_data_dir("workspace-import");
    let app = router(ServerConfig::for_test(data_dir.clone())).await.unwrap();
    let send = |method: &'static str, uri: String, who: &str, body: Value| {
        let app = app.clone();
        let request = json_request(method, &uri, who, body);
        async move { app.oneshot(request).await.unwrap() }
    };
    let (_, _) = register_account(&app, "import-admin@example.com").await;
    let (owner, _) = register_account(&app, "import-owner@example.com").await;
    let (member, _) = register_account(&app, "import-ada@example.com").await;
    let workspace_id = create_workspace(&app, &owner).await;
    let listed = response_json(
        app.clone()
            .oneshot(auth_request("GET", "/v1/workspaces", &owner))
            .await
            .unwrap(),
    )
    .await;
    let organization_id = listed[0]["organization_id"].as_str().unwrap().to_owned();
    join(
        &app,
        &owner,
        "organizations",
        &organization_id,
        "import-ada@example.com",
        "member",
    )
    .await;

    // A workspace worth moving: a folder, two files, a card citing a passage
    // and a whole file, a lifecycle change, a task with a checklist, a comment.
    let folder = response_json(
        send(
            "POST",
            format!("/v1/workspaces/{workspace_id}/folders"),
            &owner,
            json!({"name": "Policies", "parent_id": null}),
        )
        .await,
    )
    .await;
    let mut ids = Vec::new();
    for (title, content) in [
        ("Refund policy", "Refunds are issued within fourteen days of purchase."),
        ("Shipping notes", "Parcels leave the warehouse every weekday."),
    ] {
        let created = send(
            "POST",
            format!("/v1/workspaces/{workspace_id}/artifacts/text"),
            &owner,
            json!({"title": title, "content": content}),
        )
        .await;
        ids.push(response_json(created).await["id"].as_str().unwrap().to_owned());
    }
    wait_for_indexed_artifacts(&app, &owner, &workspace_id, 2).await;
    send(
        "POST",
        format!("/v1/workspaces/{workspace_id}/artifacts/bulk"),
        &owner,
        json!({"action": "move", "artifact_ids": [ids[0]], "folder_id": folder["id"]}),
    )
    .await;
    let hits = response_json(
        send(
            "POST",
            format!("/v1/workspaces/{workspace_id}/search"),
            &owner,
            json!({"query": "parcels"}),
        )
        .await,
    )
    .await;
    let chunk_id = hits[0]["chunk_id"].as_str().unwrap().to_owned();
    let card = send(
        "POST",
        format!("/v1/workspaces/{workspace_id}/memory-cards"),
        &owner,
        json!({
            "title": "Dispatch rhythm", "body_markdown": "Parcels leave every weekday.", "source": "test",
            "citations": [
                {"artifact_id": ids[1], "chunk_id": chunk_id, "title": "Shipping notes", "path": "x", "start_line": null, "end_line": null, "confidence": null},
                {"artifact_id": ids[0], "chunk_id": null, "title": "Refund policy", "path": "x", "start_line": null, "end_line": null, "confidence": null},
            ],
        }),
    )
    .await;
    assert_eq!(card.status(), 201);
    send(
        "PUT",
        format!("/v1/artifacts/{}/lifecycle", ids[0]),
        &owner,
        json!({"status": "verified", "review_note": "Checked."}),
    )
    .await;
    let task = send(
        "POST",
        format!("/v1/workspaces/{workspace_id}/tasks"),
        &owner,
        json!({"title": "Check the policy", "description": "Read it.", "status": "open", "priority": "high", "artifact_id": ids[0]}),
    )
    .await;
    let task_id = response_json(task).await["id"].as_str().unwrap().to_owned();
    send(
        "POST",
        format!("/v1/tasks/{task_id}/checklist"),
        &owner,
        json!({"body": "Read it twice"}),
    )
    .await;
    send(
        "POST",
        format!("/v1/artifacts/{}/comments", ids[0]),
        &owner,
        json!({"body": "Looks right to me."}),
    )
    .await;

    let archive = to_bytes(
        app.clone()
            .oneshot(auth_request(
                "GET",
                &format!("/v1/workspaces/{workspace_id}/export"),
                &owner,
            ))
            .await
            .unwrap()
            .into_body(),
        usize::MAX,
    )
    .await
    .unwrap()
    .to_vec();

    let import = |archive: Vec<u8>, who: &str, query: &str| {
        let app = app.clone();
        let request = Request::builder()
            .method("POST")
            .uri(format!(
                "/v1/workspaces/import?organization_id={organization_id}{query}"
            ))
            .header("authorization", who)
            .header("content-type", "application/gzip")
            .body(Body::from(archive))
            .unwrap();
        async move { app.oneshot(request).await.unwrap() }
    };
    let workspace_count = || {
        let app = app.clone();
        let request = auth_request("GET", "/v1/workspaces", &owner);
        async move {
            response_json(app.oneshot(request).await.unwrap())
                .await
                .as_array()
                .unwrap()
                .len()
        }
    };
    assert_eq!(workspace_count().await, 1);

    // A dry run reports what is in the archive and writes nothing.
    let dry = import(archive.clone(), &owner, "&dry_run=true").await;
    assert_eq!(dry.status(), 200);
    let dry = response_json(dry).await;
    assert_eq!(dry["dry_run"], true);
    assert_eq!(dry["ok"], true);
    assert_eq!(dry["workspace_name"], "Workspace");
    assert_eq!(dry["counts"]["artifacts"], 2);
    assert_eq!(dry["counts"]["memory_cards"], 1);
    assert_eq!(dry["problems"].as_array().unwrap().len(), 0);
    assert!(dry["workspace"].is_null());
    assert_eq!(workspace_count().await, 1, "a dry run creates no workspace");

    // Not an archive, a damaged one, and someone who may not create workspaces.
    assert_eq!(import(b"hello".to_vec(), &owner, "").await.status(), 400);
    let mut damaged = repomemo_api::read_archive_entries(archive.as_slice(), 1 << 26).unwrap();
    for (name, bytes) in damaged.iter_mut() {
        if name == "workspace.json" {
            let text = String::from_utf8(bytes.clone())
                .unwrap()
                .replace("Dispatch rhythm", "Dispatch Rhythm");
            *bytes = text.into_bytes();
        }
    }
    let mut encoder = repomemo_api::ArchiveEncoder::new();
    for (name, bytes) in &damaged {
        encoder.add(name, bytes, 0).unwrap();
    }
    let tampered = encoder.finish().unwrap();
    let refused = import(tampered, &owner, "").await;
    assert_eq!(refused.status(), 400);
    assert!(response_json(refused).await["error"]["message"]
        .as_str()
        .unwrap()
        .contains("checksum"));
    assert_eq!(import(archive.clone(), &member, "").await.status(), 403);
    assert_eq!(workspace_count().await, 1, "nothing was left by the refusals");

    // The import itself.
    let imported = import(archive.clone(), &owner, "&name=Moved").await;
    assert_eq!(imported.status(), 201);
    let report = response_json(imported).await;
    assert_eq!(report["ok"], true);
    assert_eq!(report["workspace"]["workspace"]["name"], "Moved");
    assert_eq!(report["widened_citations"], 0, "the passage was found again");
    let new_id = report["workspace"]["workspace"]["id"].as_str().unwrap().to_owned();
    assert_ne!(new_id, workspace_id);
    assert_eq!(workspace_count().await, 2);

    let get = |uri: String| {
        let app = app.clone();
        let request = auth_request("GET", &uri, &owner);
        async move { response_json(app.oneshot(request).await.unwrap()).await }
    };
    wait_for_indexed_artifacts(&app, &owner, &new_id, 2).await;
    let files = get(format!("/v1/workspaces/{new_id}/artifacts")).await;
    let files = files.as_array().unwrap();
    assert_eq!(files.len(), 2);
    let refund = files.iter().find(|file| file["title"] == "Refund policy").unwrap();
    let shipping = files.iter().find(|file| file["title"] == "Shipping notes").unwrap();
    assert_ne!(refund["id"], ids[0], "records get new ids");
    let folders = get(format!("/v1/workspaces/{new_id}/folders")).await;
    assert_eq!(folders[0]["name"], "Policies");
    assert_eq!(refund["folder_id"], folders[0]["id"]);
    assert!(shipping["folder_id"].is_null());
    let text = get(format!("/v1/artifacts/{}", refund["id"].as_str().unwrap())).await;
    assert!(text["content_preview"].as_str().unwrap().contains("fourteen days"));

    let lifecycle = get(format!("/v1/artifacts/{}/lifecycle", refund["id"].as_str().unwrap())).await;
    assert_eq!(lifecycle["status"], "verified");
    let history = get(format!(
        "/v1/artifacts/{}/lifecycle/history",
        refund["id"].as_str().unwrap()
    ))
    .await;
    assert_eq!(history.as_array().unwrap().len(), 1);
    let comments = get(format!("/v1/artifacts/{}/comments", refund["id"].as_str().unwrap())).await;
    let body = comments[0]["body"].as_str().unwrap();
    assert!(body.starts_with("Originally written by Person on "), "{body}");
    assert!(body.ends_with("Looks right to me."), "{body}");
    assert_eq!(
        comments[0]["author"]["email"], "import-owner@example.com",
        "credited to the importer"
    );
    let tasks = get(format!("/v1/workspaces/{new_id}/tasks")).await;
    assert_eq!(tasks[0]["title"], "Check the policy");
    assert_eq!(tasks[0]["artifact_id"], refund["id"]);
    assert!(tasks[0]["description"]
        .as_str()
        .unwrap()
        .contains("Created by Person in the exported workspace."));
    let checklist = get(format!("/v1/tasks/{}/checklist", tasks[0]["id"].as_str().unwrap())).await;
    assert_eq!(checklist[0]["body"], "Read it twice");

    let cards = get(format!("/v1/workspaces/{new_id}/memory-cards")).await;
    assert_eq!(cards[0]["title"], "Dispatch rhythm");
    assert_eq!(cards[0]["evidence_count"], 2);
    assert_eq!(cards[0]["needs_review"], false);
    let card = get(format!("/v1/memory-cards/{}", cards[0]["id"].as_str().unwrap())).await;
    let evidence = card["evidence"].as_array().unwrap();
    assert!(evidence
        .iter()
        .any(|item| item["target_type"] == "chunk" && item["artifact_id"] == shipping["id"] && item["exists"] == true));
    assert!(evidence
        .iter()
        .any(|item| item["target_type"] == "artifact" && item["artifact_id"] == refund["id"]));

    // The new workspace answers searches, and the old one is untouched.
    let found = response_json(
        send(
            "POST",
            format!("/v1/workspaces/{new_id}/search"),
            &owner,
            json!({"query": "parcels"}),
        )
        .await,
    )
    .await;
    assert_eq!(found[0]["title"], "Shipping notes");
    assert_eq!(
        get(format!("/v1/workspaces/{workspace_id}/artifacts"))
            .await
            .as_array()
            .unwrap()
            .len(),
        2
    );
    let activity = get(format!("/v1/workspaces/{new_id}/activity")).await;
    assert!(activity
        .as_array()
        .unwrap()
        .iter()
        .any(|event| event["action"] == "workspace_imported"));
    let _ = std::fs::remove_dir_all(data_dir);
}

#[tokio::test]
async fn a_local_workspace_archived_by_the_desktop_app_imports_with_its_memory_and_citations() {
    // The desktop app's local workspace: one file, indexed, and a memory card citing a passage of it.
    let local_dir = temp_data_dir("local-workspace");
    let core = repomemo_api::RepoMemoCore::boot(local_dir.clone()).await.unwrap();
    let local = core.create_workspace("On my laptop".to_owned()).await.unwrap();
    let note = core
        .import_text(
            local.id.clone(),
            "Runbook".to_owned(),
            "Restart the worker before the queue is drained.".to_owned(),
            Some("Markdown".to_owned()),
        )
        .await
        .unwrap();
    core.index_workspace(local.id.clone()).await.unwrap();
    let chunk_id = core.get_artifact(note.id.clone()).await.unwrap().chunks[0].id.clone();
    core.create_memory_card(repomemo_domain::CreateMemoryCardRequest {
        workspace_id: local.id.clone(),
        title: "Worker restarts".to_owned(),
        body_markdown: "Restart the worker first.".to_owned(),
        source: "manual".to_owned(),
        confidence: None,
        author_user_id: None,
        citations: vec![repomemo_domain::Citation {
            locator: None,
            artifact_id: note.id.clone(),
            chunk_id: Some(chunk_id),
            title: note.title.clone(),
            path: note.path.clone(),
            start_line: None,
            end_line: None,
            confidence: None,
            commit: None,
            last_author: None,
            last_changed_at: None,
        }],
    })
    .await
    .unwrap();
    let archive_path = local_dir.join("laptop.tar.gz");
    core.export_workspace_archive(&local.id, &archive_path).await.unwrap();
    let archive = std::fs::read(&archive_path).unwrap();
    drop(core);

    let data_dir = temp_data_dir("local-import");
    let app = router(ServerConfig::for_test(data_dir.clone())).await.unwrap();
    let (_, _) = register_account(&app, "laptop-admin@example.com").await;
    let (owner, _) = register_account(&app, "laptop-owner@example.com").await;
    let existing = create_workspace(&app, &owner).await;
    let listed = response_json(
        app.clone()
            .oneshot(auth_request("GET", "/v1/workspaces", &owner))
            .await
            .unwrap(),
    )
    .await;
    let organization_id = listed[0]["organization_id"].as_str().unwrap().to_owned();
    assert!(!existing.is_empty());

    let import = |query: &'static str| {
        let app = app.clone();
        let request = Request::builder()
            .method("POST")
            .uri(format!(
                "/v1/workspaces/import?organization_id={organization_id}{query}"
            ))
            .header("authorization", &owner)
            .header("content-type", "application/gzip")
            .body(Body::from(archive.clone()))
            .unwrap();
        async move { app.oneshot(request).await.unwrap() }
    };

    // The server reads it like any other archive: checked first, nothing written.
    let dry = response_json(import("&dry_run=true").await).await;
    assert_eq!(dry["ok"], true, "{dry}");
    assert_eq!(dry["workspace_name"], "On my laptop");
    assert_eq!(dry["counts"]["artifacts"], 1);
    assert_eq!(dry["counts"]["memory_cards"], 1);
    assert_eq!(dry["counts"]["citations"], 1);
    assert_eq!(dry["problems"].as_array().unwrap().len(), 0);

    let imported = import("&name=From%20my%20laptop").await;
    assert_eq!(imported.status(), 201);
    let report = response_json(imported).await;
    assert_eq!(report["ok"], true, "{report}");
    assert_eq!(report["widened_citations"], 0, "the cited passage was found again");
    let new_id = report["workspace"]["workspace"]["id"].as_str().unwrap().to_owned();
    wait_for_indexed_artifacts(&app, &owner, &new_id, 1).await;

    let get = |uri: String| {
        let app = app.clone();
        let request = auth_request("GET", &uri, &owner);
        async move { response_json(app.oneshot(request).await.unwrap()).await }
    };
    let files = get(format!("/v1/workspaces/{new_id}/artifacts")).await;
    assert_eq!(files[0]["title"], "Runbook");
    let cards = get(format!("/v1/workspaces/{new_id}/memory-cards")).await;
    assert_eq!(cards[0]["title"], "Worker restarts");
    assert_eq!(cards[0]["evidence_count"], 1);
    assert_eq!(cards[0]["needs_review"], false);
    let card = get(format!("/v1/memory-cards/{}", cards[0]["id"].as_str().unwrap())).await;
    let evidence = card["evidence"].as_array().unwrap();
    assert!(evidence
        .iter()
        .any(|item| item["target_type"] == "chunk" && item["artifact_id"] == files[0]["id"] && item["exists"] == true));
    // The imported card has revision 1 with its imported text and the passage it cites, not revision 0 (V0.6.12).
    let revisions = get(format!(
        "/v1/memory-cards/{}/revisions",
        cards[0]["id"].as_str().unwrap()
    ))
    .await;
    assert_eq!(revisions.as_array().unwrap().len(), 1, "{revisions}");
    assert_eq!(revisions[0]["revision"], 1);
    assert_eq!(revisions[0]["body_markdown"], "Restart the worker first.");
    assert_eq!(revisions[0]["citations"].as_array().unwrap().len(), 1);
    assert_eq!(revisions[0]["citations"][0]["currency"], "current");
    let _ = std::fs::remove_dir_all(local_dir);
    let _ = std::fs::remove_dir_all(data_dir);
}

#[tokio::test]
async fn an_archive_that_claims_far_more_than_it_is_made_of_is_refused_before_it_is_unpacked() {
    let data_dir = temp_data_dir("import-bomb");
    let app = router(ServerConfig::for_test(data_dir.clone())).await.unwrap();
    let (_, _) = register_account(&app, "bomb-admin@example.com").await;
    let (owner, _) = register_account(&app, "bomb-owner@example.com").await;
    let _ = create_workspace(&app, &owner).await;
    let listed = response_json(
        app.clone()
            .oneshot(auth_request("GET", "/v1/workspaces", &owner))
            .await
            .unwrap(),
    )
    .await;
    let organization_id = listed[0]["organization_id"].as_str().unwrap().to_owned();

    // A few hundred bytes of archive whose manifest lists a file of 300 MiB.
    let manifest = repomemo_domain::ArchiveManifest {
        format: repomemo_domain::ARCHIVE_FORMAT.to_owned(),
        format_version: repomemo_domain::ARCHIVE_FORMAT_VERSION,
        created_at: "2026-10-16T10:00:00Z".to_owned(),
        app_version: "0.2.52".to_owned(),
        workspace_name: "Bomb".to_owned(),
        counts: repomemo_domain::ArchiveCounts::default(),
        data_sha256: String::new(),
        data_bytes: 10,
        blobs: vec![repomemo_domain::ArchiveBlob {
            hash: "0".repeat(64),
            size_bytes: 300 * 1024 * 1024,
        }],
    };
    let mut encoder = repomemo_api::ArchiveEncoder::new();
    encoder
        .add("manifest.json", &serde_json::to_vec(&manifest).unwrap(), 0)
        .unwrap();
    let archive = encoder.finish().unwrap();
    assert!(archive.len() < 2_000);

    let response = app
        .clone()
        .oneshot(
            Request::builder()
                .method("POST")
                .uri(format!(
                    "/v1/workspaces/import?organization_id={organization_id}&dry_run=true"
                ))
                .header("authorization", &owner)
                .header("content-type", "application/gzip")
                .body(Body::from(archive))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(response.status(), 200);
    let report = response_json(response).await;
    assert_eq!(report["ok"], false, "{report}");
    assert!(
        report["problems"][0].as_str().unwrap().contains("compression bomb"),
        "{report}"
    );
    let _ = std::fs::remove_dir_all(data_dir);
}

/// E6: the activity feed (who did what, with the summary) is for owners and administrators; a viewer's
/// stream carries a `changed` notice with the kind of change instead.
#[tokio::test]
async fn a_viewers_stream_gets_a_changed_notice_where_an_owner_gets_the_activity() {
    use axum::body::Body;
    use tokio_stream::StreamExt;
    let data_dir = temp_data_dir("event-activity-roles");
    let app = router(ServerConfig::for_test(data_dir.clone())).await.unwrap();
    let (owner, _) = register_account(&app, "feed-owner@example.com").await;
    let (viewer, _) = register_account(&app, "feed-viewer@example.com").await;
    let workspace_id = create_workspace(&app, &owner).await;
    join(
        &app,
        &owner,
        "workspaces",
        &workspace_id,
        "feed-viewer@example.com",
        "viewer",
    )
    .await;

    let open = |who: &str| {
        let app = app.clone();
        let request = auth_request("GET", &format!("/v1/workspaces/{workspace_id}/events"), who);
        async move {
            let response = app.oneshot(request).await.unwrap();
            assert_eq!(response.status(), 200);
            let body: Body = response.into_body();
            body.into_data_stream()
        }
    };
    let mut owner_stream = open(&owner).await;
    let mut viewer_stream = open(&viewer).await;

    // The owner creates a task; the workspace records who did it.
    let created = app
        .clone()
        .oneshot(json_request(
            "POST",
            &format!("/v1/workspaces/{workspace_id}/tasks"),
            &owner,
            json!({"title": "Secret plans", "description": "", "status": "open", "priority": "medium"}),
        ))
        .await
        .unwrap();
    assert_eq!(created.status(), 201);

    // The first message of a stream that is not a job is the activity (or the notice).
    async fn next_text(
        stream: &mut (impl tokio_stream::Stream<Item = Result<axum::body::Bytes, axum::Error>> + Unpin),
    ) -> String {
        let mut text = String::new();
        let deadline = std::time::Duration::from_secs(10);
        while !text.contains("\n\n") {
            let chunk = tokio::time::timeout(deadline, stream.next())
                .await
                .expect("the stream should deliver the event")
                .expect("the stream stays open")
                .expect("a readable chunk");
            text.push_str(&String::from_utf8_lossy(&chunk));
        }
        text
    }
    let owner_message = next_text(&mut owner_stream).await;
    assert!(owner_message.contains("event: activity"), "{owner_message}");
    assert!(
        owner_message.contains("feed-owner@example.com") || owner_message.contains("Person"),
        "{owner_message}"
    );
    assert!(
        owner_message.contains("Secret plans") || owner_message.contains("task_created"),
        "{owner_message}"
    );

    let viewer_message = next_text(&mut viewer_stream).await;
    assert!(viewer_message.contains("event: changed"), "{viewer_message}");
    assert!(
        viewer_message.contains("task_created"),
        "the kind of change is named: {viewer_message}"
    );
    for private in [
        "feed-owner@example.com",
        "Person",
        "Secret plans",
        "actor",
        "summary",
        "created_at",
    ] {
        assert!(
            !viewer_message.contains(private),
            "a viewer's stream must not carry {private}: {viewer_message}"
        );
    }
    let _ = std::fs::remove_dir_all(data_dir);
}

/// E9: an organization role change reaches only the workspaces whose access came from the organization.
/// A person a workspace removed stays removed, and a role the workspace set itself stays.
#[tokio::test]
async fn an_organization_role_change_does_not_undo_what_a_workspace_set_itself() {
    let data_dir = temp_data_dir("org-role-origin");
    let app = router(ServerConfig::for_test(data_dir.clone())).await.unwrap();
    let (owner, _) = register_account(&app, "origin-owner@example.com").await;
    let (_, ada) = register_account(&app, "origin-ada@example.com").await;
    let ada_id = ada["user"]["id"].as_str().unwrap().to_owned();
    let (_, _) = register_account(&app, "origin-grace@example.com").await;
    let (_, _) = register_account(&app, "origin-linus@example.com").await;
    let send = |method: &'static str, uri: String, body: Value| {
        let app = app.clone();
        let request = json_request(method, &uri, &owner, body);
        async move { app.oneshot(request).await.unwrap() }
    };
    let organization = response_json(send("POST", "/v1/organizations".to_owned(), json!({"name": "Origin"})).await)
        .await["id"]
        .as_str()
        .unwrap()
        .to_owned();
    let workspace_id = response_json(
        send(
            "POST",
            "/v1/workspaces".to_owned(),
            json!({"organization_id": organization, "name": "Origin workspace"}),
        )
        .await,
    )
    .await["workspace"]["id"]
        .as_str()
        .unwrap()
        .to_owned();
    for email in [
        "origin-ada@example.com",
        "origin-grace@example.com",
        "origin-linus@example.com",
    ] {
        join(&app, &owner, "organizations", &organization, email, "member").await;
    }
    let role_of = |email: &'static str| {
        let listing = send("GET", format!("/v1/workspaces/{workspace_id}/members"), json!(null));
        async move {
            let members = response_json(listing.await).await;
            members
                .as_array()
                .unwrap()
                .iter()
                .find(|member| member["user"]["email"] == email)
                .map(|member| member["role"].as_str().unwrap().to_owned())
        }
    };
    let set_organization_role = |email: &'static str, role: &'static str| {
        let reply = send(
            "PUT",
            format!("/v1/organizations/{organization}/members"),
            json!({"email": email, "role": role}),
        );
        async move { assert_eq!(reply.await.status(), 200, "{email} becomes {role} in the organization") }
    };
    for email in [
        "origin-ada@example.com",
        "origin-grace@example.com",
        "origin-linus@example.com",
    ] {
        assert_eq!(
            role_of(email).await.as_deref(),
            Some("member"),
            "{email} joined with the organization"
        );
    }

    // The workspace removes Ada and makes Grace a viewer.
    assert_eq!(
        send(
            "DELETE",
            format!("/v1/workspaces/{workspace_id}/members/{ada_id}"),
            json!(null)
        )
        .await
        .status(),
        204
    );
    assert_eq!(
        send(
            "PUT",
            format!("/v1/workspaces/{workspace_id}/members"),
            json!({"email": "origin-grace@example.com", "role": "viewer"}),
        )
        .await
        .status(),
        200
    );

    // The organization raises everyone to administrator: only the one who follows the organization follows it.
    for email in [
        "origin-ada@example.com",
        "origin-grace@example.com",
        "origin-linus@example.com",
    ] {
        set_organization_role(email, "admin").await;
    }
    assert_eq!(
        role_of("origin-ada@example.com").await,
        None,
        "a removed person stays removed"
    );
    assert_eq!(
        role_of("origin-grace@example.com").await.as_deref(),
        Some("viewer"),
        "a viewer stays a viewer"
    );
    assert_eq!(
        role_of("origin-linus@example.com").await.as_deref(),
        Some("admin"),
        "the rest follows the organization"
    );
    set_organization_role("origin-linus@example.com", "member").await;
    assert_eq!(
        role_of("origin-linus@example.com").await.as_deref(),
        Some("member"),
        "and follows it back down"
    );

    // Adding Ada to the workspace on purpose makes her role the workspace's own.
    assert_eq!(
        send(
            "PUT",
            format!("/v1/workspaces/{workspace_id}/members"),
            json!({"email": "origin-ada@example.com", "role": "member"}),
        )
        .await
        .status(),
        200
    );
    set_organization_role("origin-ada@example.com", "admin").await;
    assert_eq!(role_of("origin-ada@example.com").await.as_deref(), Some("member"));

    // Leaving the organization and coming back starts afresh.
    assert_eq!(
        send(
            "DELETE",
            format!("/v1/organizations/{organization}/members/{ada_id}"),
            json!(null)
        )
        .await
        .status(),
        204
    );
    assert_eq!(role_of("origin-ada@example.com").await, None);
    join(
        &app,
        &owner,
        "organizations",
        &organization,
        "origin-ada@example.com",
        "member",
    )
    .await;
    assert_eq!(role_of("origin-ada@example.com").await.as_deref(), Some("member"));
    let _ = std::fs::remove_dir_all(data_dir);
}
