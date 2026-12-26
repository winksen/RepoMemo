//! Each format that RepoMemo reads (V0.14.42 and after): a file is uploaded, previewed, and found by a word only it holds.

use std::path::Path;

use repomemo_api::RepoMemoCore;
use repomemo_domain::{Chunk, DocumentPreview, SearchRequest};
use repomemo_ingestion::document_preview;

/// Uploads and indexes a file beside another one, looks for `word`, and gives the passages of the file and its preview.
async fn read(name: &str, bytes: &[u8], word: &str) -> (Vec<Chunk>, DocumentPreview) {
    let directory = std::env::temp_dir().join(format!("repomemo-format-{name}-{}", std::process::id()));
    let core = RepoMemoCore::boot(directory.clone()).await.unwrap();
    let workspace = core.create_workspace("Formats".to_owned()).await.unwrap().id;
    let mut chunks = Vec::new();
    for (name, bytes) in [("other.txt", &b"Nothing of interest."[..]), (name, bytes)] {
        let upload = core.import_upload(workspace.clone(), name.to_owned(), bytes.to_vec(), None);
        let file = upload.await.unwrap();
        core.index_artifact(file.id.clone()).await.unwrap();
        chunks = core.get_artifact(file.id).await.unwrap().chunks;
    }
    let request = SearchRequest {
        workspace_id: workspace,
        query: word.to_owned(),
        ..Default::default()
    };
    let found = core.search_workspace(request).await.unwrap();
    assert_eq!(
        found.first().map(|hit| hit.path.as_str()),
        Some(name),
        "{word}: {chunks:?}"
    );
    core.storage().close().await;
    let _ = std::fs::remove_dir_all(directory);
    (chunks, document_preview(Path::new(name), bytes))
}

#[tokio::test]
async fn csv_and_tsv_are_tables() {
    // Windows-1252, a semicolon as in a French Excel, and a cell of two lines that holds the separator.
    let french = "Ville;Coût\r\nMetz;40\r\n\"Vandœuvre; sud\r\ngare\";1 200\r\n";
    let french: Vec<u8> = french
        .chars()
        .map(|letter| if letter == 'œ' { 0x9c } else { letter as u8 })
        .collect();
    let (chunks, preview) = read("sites.csv", &french, "Vandœuvre").await;
    assert!(chunks[0].text.contains("Ville: Metz; Coût: 40"), "{}", chunks[0].text);
    let DocumentPreview::Sheets { sheets, .. } = preview else {
        panic!("{preview:?}")
    };
    assert_eq!(sheets[0].name, "sites");
    assert_eq!(sheets[0].rows[2], ["Vandœuvre; sud\ngare", "1 200"]);

    let rows: String = (1..=300).map(|n| format!("Crate {n}, large\tHall {n}\n")).collect();
    let (chunks, _) = read("stock.tsv", format!("Item\tPlace\n{rows}").as_bytes(), "\"Hall 287\"").await;
    assert!(chunks.len() > 2 && chunks.iter().all(|chunk| chunk.text.contains("Item | Place")));
    assert!(chunks
        .iter()
        .any(|chunk| chunk.text.contains("Item: Crate 287, large; Place: Hall 287")));
}
