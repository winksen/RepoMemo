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

#[tokio::test]
async fn an_attachment_is_a_file_that_leads_back_to_its_mail() {
    let directory = std::env::temp_dir().join(format!("repomemo-attachments-{}", std::process::id()));
    let core = RepoMemoCore::boot(directory.clone()).await.unwrap();
    let workspace = core.create_workspace("Mail".to_owned()).await.unwrap().id;
    let bytes = "From: ada@example.com\r\nSubject: Quote\r\nMIME-Version: 1.0\r\nContent-Type: multipart/mixed; boundary=\"m\"\r\n\r\n\
        --m\r\nContent-Type: text/plain\r\n\r\nThe quote is attached.\r\n\
        --m\r\nContent-Type: image/png\r\nContent-ID: <logo>\r\nContent-Disposition: inline; filename=\"logo.png\"\r\n\r\npicture\r\n\
        --m\r\nContent-Type: text/markdown\r\nContent-Disposition: attachment; filename=\"../quote.md\"\r\n\r\n# Quote\n\nHydraulic crane, 900 euros.\r\n\
        --m\r\nContent-Type: application/acad\r\nContent-Disposition: attachment; filename=\"plans.dwg\"\r\n\r\nAC1032\r\n--m--\r\n";
    let mail = core
        .import_upload(workspace.clone(), "quote.eml".to_owned(), bytes.into(), None)
        .await
        .unwrap();
    for _ in 0..2 {
        let files = core.mail_attachments(&mail).await.unwrap();
        let kept = core.keep_attachments(&mail, files, None).await.unwrap();
        let paths: Vec<&str> = kept.iter().map(|file| file.path.as_str()).collect();
        assert_eq!(paths, ["quote.eml/quote.md"]);
        core.index_artifact(kept[0].id.clone()).await.unwrap();
    }
    core.index_artifact(mail.id.clone()).await.unwrap();

    assert_eq!(found(&core, &workspace, "hydraulic").await[0].0, "quote.eml/quote.md");
    let attached = core.artifact_mentions(&mail.id).await.unwrap().mentions;
    assert_eq!((attached.len(), attached[0].kind.as_str()), (1, "attachment"));
    let back = core
        .artifact_mentions(&attached[0].artifact_id)
        .await
        .unwrap()
        .mentioned_in;
    assert_eq!(back[0].artifact_id, mail.id);
    let metadata = core.storage().get_artifact(&mail.id).await.unwrap().metadata;
    let left_out = metadata["document"]["reading"]["left_out"].to_string();
    assert_eq!(left_out, "[\"Attachments of a kind that is not read: plans.dwg.\"]");
    core.storage().close().await;
    let _ = std::fs::remove_dir_all(directory);
}

#[tokio::test]
async fn a_word_at_the_end_of_a_very_long_file_is_found() {
    let directory = std::env::temp_dir().join(format!("repomemo-long-{}", std::process::id()));
    let core = RepoMemoCore::boot(directory.clone()).await.unwrap();
    let workspace = core.create_workspace("Mail".to_owned()).await.unwrap().id;
    // Longer than the three million characters that were read before.
    let mut body = "The dock is checked every day and its state is written down.\n".repeat(55_000);
    body.push_str("The last line names the zeppelin.");
    index(&core, &workspace, "log.eml", &mail("long", 14, "", &body)).await;
    assert_eq!(found(&core, &workspace, "zeppelin").await[0].0, "log.eml");
    core.storage().close().await;
    let _ = std::fs::remove_dir_all(directory);
}
