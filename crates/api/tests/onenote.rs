//! A OneNote section in a workspace (V0.14.37): a passage names its page.

use repomemo_api::RepoMemoCore;

#[tokio::test]
async fn a_passage_of_a_section_names_its_page() {
    let directory = std::env::temp_dir().join(format!("repomemo-onenote-{}", std::process::id()));
    let core = RepoMemoCore::boot(directory.clone()).await.unwrap();
    let workspace = core.create_workspace("Notes".to_owned()).await.unwrap().id;
    let section = include_bytes!("samples/section.one").to_vec();
    let file = core
        .import_upload(workspace, "Site notes.one".to_owned(), section, None)
        .await
        .unwrap();
    core.index_artifact(file.id.clone()).await.unwrap();

    let chunks = core.get_artifact(file.id).await.unwrap().chunks;
    let page = chunks.iter().find(|chunk| chunk.text.contains("Test 1")).unwrap();
    assert_eq!(page.heading_path.as_deref(), Some("Site notes > Test Page 2"));
    core.storage().close().await;
    let _ = std::fs::remove_dir_all(directory);
}
