//! A cache of document previews on disk (V0.11.124, audit SA-9).
//!
//! A preview depends only on the stored content and the kind of document, so it is kept under the content's hash and the
//! file's extension, in `previews/` of the data folder. Fifty people opening the same heavy document start one reader, not
//! fifty. The folder is held under a size the operator sets (`REPOMEMO_PREVIEW_CACHE_MB`, 0 turns the cache off): when
//! a new preview would pass it, the oldest ones go first. A preview that says it could not be read is never kept, since
//! the next try may work.

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

use repomemo_domain::DocumentPreview;

/// The cache's size in MiB unless the operator says otherwise.
pub const DEFAULT_PREVIEW_CACHE_MB: u64 = 256;

static CAP_MB: AtomicU64 = AtomicU64::new(DEFAULT_PREVIEW_CACHE_MB);

/// Sets the size the cache is held under, in MiB; 0 turns it off.
pub fn set_preview_cache_mb(megabytes: u64) {
    CAP_MB.store(megabytes, Ordering::Relaxed);
}

fn folder(data_dir: &Path) -> PathBuf {
    data_dir.join("previews")
}

/// The file name of a preview: the content's hash and the extension (a `.xls` and a `.xlsx` of the same bytes read alike
/// only by accident), both reduced to letters and digits.
fn file_name(content_hash: &str, path: &str) -> Option<String> {
    let clean = |text: &str| {
        text.chars()
            .filter(char::is_ascii_alphanumeric)
            .collect::<String>()
            .to_ascii_lowercase()
    };
    let hash = clean(content_hash);
    let extension = clean(
        Path::new(path)
            .extension()
            .and_then(|value| value.to_str())
            .unwrap_or_default(),
    );
    (!hash.is_empty() && hash.len() <= 128).then(|| format!("{hash}-{extension}.json"))
}

/// The kept preview of this content, if there is one.
pub fn cached_preview(data_dir: &Path, content_hash: &str, path: &str) -> Option<DocumentPreview> {
    if CAP_MB.load(Ordering::Relaxed) == 0 {
        return None;
    }
    let bytes = std::fs::read(folder(data_dir).join(file_name(content_hash, path)?)).ok()?;
    serde_json::from_slice(&bytes).ok()
}

/// Keeps a preview, unless the cache is off or the preview is the answer of a reader that failed.
pub fn keep_preview(data_dir: &Path, content_hash: &str, path: &str, preview: &DocumentPreview) {
    let cap = CAP_MB.load(Ordering::Relaxed).saturating_mul(1024 * 1024);
    if cap == 0 || matches!(preview, DocumentPreview::Unavailable { .. }) {
        return;
    }
    let (Some(name), Ok(bytes)) = (file_name(content_hash, path), serde_json::to_vec(preview)) else {
        return;
    };
    if bytes.len() as u64 > cap / 4 {
        return;
    }
    let directory = folder(data_dir);
    if std::fs::create_dir_all(&directory).is_err() {
        return;
    }
    make_room(&directory, bytes.len() as u64, cap);
    let partial = directory.join(format!("{name}.part"));
    if std::fs::write(&partial, &bytes).is_ok() && std::fs::rename(&partial, directory.join(&name)).is_err() {
        let _ = std::fs::remove_file(&partial);
    }
}

/// Removes the oldest previews until `incoming` more bytes fit under `cap`.
fn make_room(directory: &Path, incoming: u64, cap: u64) {
    let Ok(entries) = std::fs::read_dir(directory) else {
        return;
    };
    let mut files: Vec<(std::time::SystemTime, u64, PathBuf)> = entries
        .filter_map(Result::ok)
        .filter_map(|entry| {
            let metadata = entry.metadata().ok()?;
            metadata.is_file().then(|| {
                (
                    metadata.modified().unwrap_or(std::time::UNIX_EPOCH),
                    metadata.len(),
                    entry.path(),
                )
            })
        })
        .collect();
    let mut total: u64 = files.iter().map(|file| file.1).sum();
    files.sort();
    for (_, size, path) in files {
        if total.saturating_add(incoming) <= cap {
            break;
        }
        if std::fs::remove_file(path).is_ok() {
            total = total.saturating_sub(size);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn text(body: &str) -> DocumentPreview {
        DocumentPreview::Text {
            text: body.to_owned(),
            truncated: false,
            approximate: false,
        }
    }

    #[test]
    fn a_preview_is_kept_by_content_and_kind_and_a_failure_is_not() {
        let dir = std::env::temp_dir().join(format!("repomemo-preview-cache-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        assert!(cached_preview(&dir, "abc123", "plan.docx").is_none());
        keep_preview(&dir, "abc123", "plan.docx", &text("hello"));
        assert!(matches!(
            cached_preview(&dir, "abc123", "other-name.docx"),
            Some(DocumentPreview::Text { text, .. }) if text == "hello"
        ));
        assert!(
            cached_preview(&dir, "abc123", "plan.pdf").is_none(),
            "another kind is another preview"
        );
        keep_preview(
            &dir,
            "def456",
            "a.docx",
            &DocumentPreview::Unavailable {
                reason: "took too long".to_owned(),
            },
        );
        assert!(cached_preview(&dir, "def456", "a.docx").is_none());
        let _ = std::fs::remove_dir_all(&dir);
    }
}
