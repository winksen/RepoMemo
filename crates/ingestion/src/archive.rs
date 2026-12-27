//! A ZIP archive's files, listed and read one at a time (V0.14.156): nothing is unpacked to disk.

use std::path::Path;

use anyhow::Result;
use repomemo_domain::DocumentPreview;

use crate::{detect_artifact_type, document_preview, is_document, is_recording, read_zip_member, zip_entries};

/// The most characters of one file shown.
const ENTRY_CHARS: usize = 100_000;

pub struct ArchiveEntry {
    pub name: String,
    pub size_bytes: u64,
    /// Its kind is one RepoMemo reads, so it can be opened here.
    pub opens: bool,
}

fn opens(name: &str) -> bool {
    let path = Path::new(name);
    let zipped = name.to_ascii_lowercase().ends_with(".zip");
    !zipped && !is_recording(path) && detect_artifact_type(path).is_some_and(|kind| kind != repomemo_domain::ArtifactType::Image)
}

/// The files of an archive, folders left out.
pub fn archive_entries(bytes: &[u8]) -> Result<Vec<ArchiveEntry>> {
    Ok(zip_entries(bytes)?
        .into_iter()
        .filter(|(name, _)| !name.ends_with('/'))
        .map(|(name, size_bytes)| ArchiveEntry {
            opens: opens(&name),
            name,
            size_bytes,
        })
        .collect())
}

/// One file of an archive as a preview.
pub fn archive_entry_preview(bytes: &[u8], name: &str) -> Result<DocumentPreview> {
    anyhow::ensure!(opens(name), "This kind of file cannot be opened from an archive");
    let member = read_zip_member(bytes, name)?;
    let path = Path::new(name);
    if is_document(path) {
        return Ok(document_preview(path, &member));
    }
    let text = repomemo_domain::decode_text_lossy(&member);
    let shown: String = text.chars().take(ENTRY_CHARS).collect();
    Ok(DocumentPreview::Text {
        truncated: shown.len() < text.len(),
        text: shown,
        approximate: false,
    })
}
