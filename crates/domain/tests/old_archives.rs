//! A workspace archive written by an earlier release is still read (V0.11.270). The fixture holds the records as
//! V0.9.176 wrote them (archive format 5, which V0.11.113 also writes).

use repomemo_domain::{ArchiveManifest, WorkspaceArchiveData};

#[test]
fn an_archive_written_by_0_9_176_is_still_read() {
    let file: serde_json::Value = serde_json::from_str(include_str!("fixtures/archive-0.9.176.json")).unwrap();
    let manifest: ArchiveManifest = serde_json::from_value(file["manifest"].clone()).unwrap();
    assert!(manifest.check().is_ok());
    assert_eq!(manifest.blob_bytes(), 52);

    let data: WorkspaceArchiveData = serde_json::from_value(file["workspace"].clone()).unwrap();
    assert_eq!(data.artifacts.len(), 1);
    assert_eq!(data.lifecycle[0].status, "verified");
    assert_eq!(data.memory_cards[0].revisions.len(), 1);
    assert_eq!(data.memory_cards[0].approvals[0].decision, "approved");
    assert_eq!(data.tasks[0].checklist.len(), 1);
    assert_eq!(data.comments[0].body, "Looks right to me.");
}
