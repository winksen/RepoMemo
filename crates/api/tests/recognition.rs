//! Text recognition in the index (V0.14.22 to V0.14.24): what it read stands beside what a file holds, and says so.

use repomemo_domain::ArtifactSummary;
use repomemo_indexer::{add_recognized_pages, add_recognized_picture, index_image_metadata, index_scan};
use repomemo_ingestion::RecognizedText;
use serde_json::json;

fn file(name: &str, kind: &str) -> ArtifactSummary {
    serde_json::from_value(json!({
        "id": "a", "workspace_id": "w", "source_id": "s", "source_name": "s", "artifact_type": kind, "title": name, "path": name,
        "content_hash": "h", "mime_type": null, "language": null, "size_bytes": 1, "status": "active",
        "created_at": "2026-01-01T00:00:00Z", "updated_at": "2026-01-01T00:00:00Z", "indexed_at": null
    }))
    .unwrap()
}

fn read(text: &str, confidence: u8) -> RecognizedText {
    RecognizedText {
        text: text.to_owned(),
        confidence,
    }
}

#[test]
fn a_recognized_page_stands_between_the_others() {
    let summary = file("lease.pdf", "file");
    let mut output = index_scan(&summary, "[page]\nCover\n[page]\n[page]\nEnd");
    add_recognized_pages(&summary, &mut output, &[(2, read("Loyer payé d'avance", 88))]);
    let places: Vec<_> = output
        .chunks
        .iter()
        .map(|chunk| (chunk.chunk_index, chunk.heading_path.as_deref()))
        .collect();
    assert_eq!(places, [(0, Some("Page 1")), (1, Some("Page 2")), (2, Some("Page 3"))]);
    assert_eq!(output.chunks[1].place().unwrap(), "Page 2 (recognised text, 88% sure)");
    assert_eq!(output.chunks[0].place().unwrap(), "Page 1 (read by an AI model)");
    assert_eq!(output.chunks[1].start_line, None);
}

#[test]
fn a_photo_gives_no_words_and_a_screenshot_does() {
    let summary = file("error.png", "image");
    let chunks = |text: &str, confidence| {
        let mut output = index_image_metadata(&summary);
        add_recognized_picture(&summary, &mut output, &read(text, confidence));
        output.chunks
    };
    assert_eq!(chunks("| ~ a .:", 90).len(), 1);
    assert_eq!(chunks("Connection refused by host", 30).len(), 1);
    let found = chunks("Connection refused\nby host", 91);
    assert_eq!((found.len(), found[1].chunk_index), (2, 1));
    assert!(found[1].text.contains("Connection refused"));
}
