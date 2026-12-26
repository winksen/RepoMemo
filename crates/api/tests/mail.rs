//! Mails in a workspace (V0.14.35): a thread is found once, and its page has its messages in order.

use repomemo_api::RepoMemoCore;
use repomemo_domain::SearchRequest;

async fn index(core: &RepoMemoCore, workspace: &str, name: &str, bytes: &[u8]) -> String {
    let file = core
        .import_upload(workspace.to_owned(), name.to_owned(), bytes.to_vec(), None)
        .await
        .unwrap();
    core.index_artifact(file.id.clone()).await.unwrap();
    file.id
}

async fn found(core: &RepoMemoCore, workspace: &str, query: &str) -> Vec<(String, String)> {
    let request = SearchRequest {
        workspace_id: workspace.to_owned(),
        query: query.to_owned(),
        ..Default::default()
    };
    let hits = core.search_workspace(request).await.unwrap();
    hits.into_iter()
        .map(|hit| (hit.path, hit.locator.unwrap_or_default()))
        .collect()
}

fn mail(id: &str, day: u8, more: &str, body: &str) -> Vec<u8> {
    format!(
        "From: Ada <ada@example.com>\r\nTo: grace@example.com\r\nSubject: Dock repair\r\nMessage-ID: <{id}@example.com>\r\n\
         Date: Tue, {day} Mar 2023 10:00:00 +0000\r\n{more}\r\n{}\r\n",
        body.replace('\n', "\r\n")
    )
    .into_bytes()
}

#[tokio::test]
async fn a_thread_shows_once_with_its_messages_in_order() {
    let directory = std::env::temp_dir().join(format!("repomemo-mail-{}", std::process::id()));
    let core = RepoMemoCore::boot(directory.clone()).await.unwrap();
    let workspace = core.create_workspace("Mail".to_owned()).await.unwrap().id;
    let last = mail(
        "three",
        16,
        "In-Reply-To: <two@example.com>\r\nReferences: <one@example.com> <two@example.com>\r\n",
        "The crane comes on Friday.\n\nOn Wed, 15 Mar 2023, Grace wrote:\n> The hydraulic crane is booked.\n>> Which crane?",
    );
    // Indexed in another order than they were sent.
    let last = index(&core, &workspace, "c.eml", &last).await;
    let first = index(
        &core,
        &workspace,
        "a.eml",
        &mail("one", 14, "", "Which crane do we need?"),
    )
    .await;
    let second = mail(
        "two",
        15,
        "In-Reply-To: <one@example.com>\r\n",
        "The hydraulic crane is booked.",
    );
    let second = index(&core, &workspace, "b.eml", &second).await;
    index(
        &core,
        &workspace,
        "other.eml",
        &mail("four", 17, "", "Another crane, another matter."),
    )
    .await;

    let hits = found(&core, &workspace, "crane").await;
    let mut files: Vec<&str> = hits.iter().map(|(path, _)| path.as_str()).collect();
    files.sort_unstable();
    files.dedup();
    assert_eq!(files.len(), 2, "{hits:?}");
    assert!(files.contains(&"other.eml"), "{hits:?}");
    assert_eq!(
        found(&core, &workspace, "Friday").await,
        [("c.eml".to_owned(), "Message".to_owned())]
    );

    let thread = core.artifact_mentions(&second).await.unwrap().thread;
    let order: Vec<&String> = thread.iter().map(|mail| &mail.artifact_id).collect();
    assert_eq!(order, [&first, &second, &last]);
    assert_eq!(thread[0].label, "Ada <ada@example.com>, 2023-03-14");

    // What the last one repeats is a passage of its own.
    let passages = core.storage().get_artifact(&last).await.unwrap().chunks;
    let quoted = passages
        .iter()
        .find(|passage| passage.text.contains("hydraulic"))
        .unwrap();
    assert_eq!(quoted.heading_path.as_deref(), Some("Earlier messages, quoted"));
    core.storage().close().await;
    let _ = std::fs::remove_dir_all(directory);
}
