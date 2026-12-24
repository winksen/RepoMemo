//! Files received from the network, kept out of memory: written to a temporary
//! file in `<data>/tmp/` while their SHA-256 and size are worked out, then
//! moved into the blob store.

use super::*;
use tokio::io::AsyncWriteExt;

/// A file being received. Each chunk goes to disk and into the hash, so what is
/// held in memory is one chunk, whatever the file's size.
pub struct StagedBlobWriter {
    path: PathBuf,
    file: tokio::fs::File,
    hasher: Sha256,
    size: u64,
    /// Removes the file when the upload fails or is abandoned.
    keep: bool,
}

/// A received file, complete and hashed, waiting to join the blob store. A
/// staged file that is dropped without being stored is deleted.
#[derive(Debug)]
pub struct StagedBlob {
    path: Option<PathBuf>,
    pub content_hash: String,
    pub size_bytes: u64,
}

impl StagedBlobWriter {
    pub async fn write(&mut self, chunk: &[u8]) -> std::io::Result<()> {
        self.file.write_all(chunk).await?;
        self.hasher.update(chunk);
        self.size += chunk.len() as u64;
        Ok(())
    }

    /// Bytes written so far.
    pub fn size(&self) -> u64 {
        self.size
    }

    pub async fn finish(mut self) -> std::io::Result<StagedBlob> {
        self.file.flush().await?;
        self.keep = true;
        Ok(StagedBlob {
            path: Some(self.path.clone()),
            content_hash: hex::encode(self.hasher.clone().finalize()),
            size_bytes: self.size,
        })
    }
}

impl StagedBlob {
    /// Where it waits.
    pub(crate) fn path(&self) -> &Path {
        self.path.as_deref().unwrap_or(Path::new(""))
    }
}

impl Drop for StagedBlobWriter {
    fn drop(&mut self) {
        if !self.keep {
            let _ = std::fs::remove_file(&self.path);
        }
    }
}

impl Drop for StagedBlob {
    fn drop(&mut self) {
        if let Some(path) = self.path.take() {
            let _ = std::fs::remove_file(path);
        }
    }
}

impl StorageEngine {
    /// Starts receiving a file into `<data>/tmp/`, or `.incoming` inside a separate blob folder.
    pub async fn begin_staged_blob(&self) -> Result<StagedBlobWriter> {
        let directory = self.staging_dir.clone();
        tokio::fs::create_dir_all(&directory).await?;
        let path = directory.join(format!("upload-{}.part", Uuid::new_v4().simple()));
        let file = tokio::fs::File::create(&path)
            .await
            .with_context(|| format!("failed to create {}", path.display()))?;
        Ok(StagedBlobWriter {
            path,
            file,
            hasher: Sha256::new(),
            size: 0,
            keep: false,
        })
    }

    /// Moves a received file into the blob store under its hash, with the same
    /// bookkeeping as [`StorageEngine::store_blob`]. A blob that is already
    /// stored keeps its file and the received copy is deleted.
    pub async fn store_staged_blob(&self, mut staged: StagedBlob, mime_type: Option<&str>) -> Result<String> {
        let content_hash = staged.content_hash.clone();
        if content_hash.len() < 4 || !content_hash.chars().all(|value| value.is_ascii_alphanumeric()) {
            bail!("content hash is invalid");
        }
        let storage_uri = self.blob_storage_uri(&content_hash);

        self.record_blob(&content_hash, &storage_uri, staged.size_bytes as i64, mime_type)
            .await?;
        let Some(source) = staged.path.take() else {
            bail!("the received file is gone");
        };
        self.files.put_file(&content_hash, &source).await?;
        Ok(storage_uri)
    }
}

/// What is known of a file that arrives in parts (V0.12.150), kept beside what has arrived.
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct PartedUpload {
    pub workspace_id: String,
    pub user_id: String,
    pub filename: String,
    pub folder_id: Option<String>,
    pub size_bytes: u64,
}

/// How long the parts of an unfinished file are kept.
const PARTS_KEPT_FOR: std::time::Duration = std::time::Duration::from_secs(24 * 3600);

impl StorageEngine {
    fn parts_dir(&self) -> PathBuf {
        self.staging_dir.join("parts")
    }

    /// The two files of an upload, `None` when that is no id of one.
    fn parts_paths(&self, upload_id: &str) -> Option<(PathBuf, PathBuf)> {
        let id = Uuid::try_parse(upload_id).ok()?.simple().to_string();
        let base = self.parts_dir().join(id);
        Some((base.with_extension("part"), base.with_extension("json")))
    }

    /// Begins a file that arrives in parts; `None` when the person has `most` unfinished ones already. The parts outlive a restart
    /// of the server.
    pub async fn begin_parted_upload(&self, upload: &PartedUpload, most: usize) -> Result<Option<String>> {
        self.forget_old_parts().await?;
        tokio::fs::create_dir_all(self.parts_dir()).await?;
        let mut unfinished = 0;
        let mut entries = tokio::fs::read_dir(self.parts_dir()).await?;
        while let Some(entry) = entries.next_entry().await? {
            let note = entry.path();
            if note.extension().is_some_and(|extension| extension == "json") {
                let kept = tokio::fs::read(&note).await.unwrap_or_default();
                let mine =
                    serde_json::from_slice::<PartedUpload>(&kept).is_ok_and(|kept| kept.user_id == upload.user_id);
                unfinished += usize::from(mine);
            }
        }
        if unfinished >= most {
            return Ok(None);
        }
        let id = Uuid::new_v4().to_string();
        let (parts, note) = self.parts_paths(&id).context("a new id is one")?;
        tokio::fs::write(&parts, b"").await?;
        tokio::fs::write(&note, serde_json::to_vec(upload)?).await?;
        Ok(Some(id))
    }

    /// An unfinished upload and how many of its bytes have arrived.
    pub async fn parted_upload(&self, upload_id: &str) -> Result<Option<(PartedUpload, u64)>> {
        let Some((parts, note)) = self.parts_paths(upload_id) else {
            return Ok(None);
        };
        match (tokio::fs::read(note).await, tokio::fs::metadata(parts).await) {
            (Ok(note), Ok(parts)) => Ok(Some((serde_json::from_slice(&note)?, parts.len()))),
            _ => Ok(None),
        }
    }

    /// Opens an upload to write its next bytes at the end. The caller lets one request at a time do so.
    pub async fn open_parts(&self, upload_id: &str) -> Result<tokio::fs::File> {
        let (parts, _) = self.parts_paths(upload_id).context("not an upload")?;
        Ok(tokio::fs::OpenOptions::new().append(true).open(parts).await?)
    }

    /// Makes one received file of the parts and forgets the upload.
    pub async fn finish_parted_upload(&self, upload_id: &str) -> Result<StagedBlob> {
        let (parts, note) = self.parts_paths(upload_id).context("not an upload")?;
        let whole = self
            .staging_dir
            .join(format!("upload-{}.part", Uuid::new_v4().simple()));
        tokio::fs::rename(&parts, &whole).await?;
        let _ = tokio::fs::remove_file(note).await;
        let mut staged = StagedBlob {
            path: Some(whole.clone()),
            content_hash: String::new(),
            size_bytes: 0,
        };
        (staged.size_bytes, staged.content_hash) = tokio::task::spawn_blocking(move || -> std::io::Result<_> {
            let mut digest = Sha256::new();
            let size = std::io::copy(&mut std::fs::File::open(whole)?, &mut digest)?;
            Ok((size, hex::encode(digest.finalize())))
        })
        .await??;
        Ok(staged)
    }

    pub async fn drop_parted_upload(&self, upload_id: &str) -> Result<()> {
        if let Some((parts, note)) = self.parts_paths(upload_id) {
            let _ = tokio::fs::remove_file(note).await;
            let _ = tokio::fs::remove_file(parts).await;
        }
        Ok(())
    }

    /// Deletes the uploads nothing was added to for a day.
    async fn forget_old_parts(&self) -> Result<()> {
        let Ok(mut entries) = tokio::fs::read_dir(self.parts_dir()).await else {
            return Ok(());
        };
        while let Some(entry) = entries.next_entry().await? {
            let path = entry.path();
            let changed = |path: &Path| std::fs::metadata(path).and_then(|found| found.modified()).ok();
            // A note is as old as its parts; one without them is nothing.
            let at = changed(&path.with_extension("part"));
            if at.is_none_or(|at| at.elapsed().is_ok_and(|age| age > PARTS_KEPT_FOR)) {
                let _ = tokio::fs::remove_file(path).await;
            }
        }
        Ok(())
    }
}

/// Deletes the files that were being received when the last process stopped; those that arrive in parts can go on.
pub(crate) async fn clear_staging(staging_dir: &Path) {
    let Ok(mut entries) = tokio::fs::read_dir(staging_dir).await else {
        return;
    };
    while let Ok(Some(entry)) = entries.next_entry().await {
        if entry.file_type().await.is_ok_and(|kind| kind.is_file()) {
            let _ = tokio::fs::remove_file(entry.path()).await;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    crate::tests_postgres::on_both! {
        async fn a_file_arrives_in_parts(storage) {
            let upload = PartedUpload {
                workspace_id: "w".into(), user_id: "u".into(), filename: "big.txt".into(), folder_id: None, size_bytes: 10,
            };
            let id = storage.begin_parted_upload(&upload, 1).await.unwrap().unwrap();
            assert!(storage.begin_parted_upload(&upload, 1).await.unwrap().is_none(), "one at a time");
            for (part, before) in [(&b"01234"[..], 0), (b"56789", 5)] {
                assert_eq!(storage.parted_upload(&id).await.unwrap().unwrap().1, before);
                let mut parts = storage.open_parts(&id).await.unwrap();
                parts.write_all(part).await.unwrap();
                parts.flush().await.unwrap();
                clear_staging(&storage.staging_dir).await;
            }
            let staged = storage.finish_parted_upload(&id).await.unwrap();
            assert_eq!((staged.size_bytes, staged.content_hash.as_str()), (10, StorageEngine::content_hash(b"0123456789").as_str()));
            storage.store_staged_blob(staged, None).await.unwrap();
            assert_eq!(storage.read_blob(&StorageEngine::content_hash(b"0123456789")).await.unwrap(), b"0123456789");
            assert!(storage.parted_upload(&id).await.unwrap().is_none());
            assert!(storage.parted_upload("../secret").await.unwrap().is_none());

            let id = storage.begin_parted_upload(&upload, 1).await.unwrap().unwrap();
            storage.drop_parted_upload(&id).await.unwrap();
            assert!(storage.begin_parted_upload(&upload, 1).await.unwrap().is_some());
        }
    }
}
