//! Text files that are not in UTF-8 (V0.14.38).

use repomemo_api::RepoMemoCore;
use repomemo_domain::SearchRequest;

#[tokio::test]
async fn an_old_text_file_shows_its_accents_and_is_found() {
    let directory = std::env::temp_dir().join(format!("repomemo-encodings-{}", std::process::id()));
    let core = RepoMemoCore::boot(directory.clone()).await.unwrap();
    let workspace = core.create_workspace("Old files".to_owned()).await.unwrap().id;
    let text = "Procès-verbal : la sécurité du bâtiment est à revoir avant l'été.";
    let western = text
        .chars()
        .map(|letter| u8::try_from(letter as u32).unwrap())
        .collect::<Vec<_>>();
    let wide = text.encode_utf16().flat_map(u16::to_le_bytes).collect::<Vec<_>>();
    for (name, bytes) in [("windows.txt", western), ("unicode.txt", wide)] {
        let file = core
            .import_upload(workspace.clone(), name.to_owned(), bytes, None)
            .await
            .unwrap();
        core.index_artifact(file.id.clone()).await.unwrap();
        let detail = core.get_artifact(file.id).await.unwrap();
        assert_eq!(detail.content_preview.as_deref(), Some(text), "{name}");
        assert_eq!(detail.chunks[0].text, text, "{name}");
    }
    let request = SearchRequest {
        workspace_id: workspace,
        query: "sécurité bâtiment".to_owned(),
        ..Default::default()
    };
    // The two say the same, so one stands for both (V0.14.96).
    let found = core.search_workspace(request).await.unwrap();
    assert_eq!((found.len(), found[0].copies.len()), (1, 1));
    core.storage().close().await;
    let _ = std::fs::remove_dir_all(directory);
}
