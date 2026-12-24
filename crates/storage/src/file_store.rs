//! Where the content of files is kept (V0.12.146): each under the SHA-256 of its bytes, written whole or not at all and never
//! changed. Everything that stores, reads or deletes content goes through [`FileStore`]; the disk is the only place today.
//! The `blobs` table says which contents there are; this only holds them.

use std::path::{Path, PathBuf};

use anyhow::{Context, Result};
use tokio::io::AsyncReadExt;
use uuid::Uuid;

/// One stored thing as its place names it, for the sweep of what nothing refers to.
pub(crate) struct Stored {
    pub name: String,
    pub age: std::time::Duration,
    place: PathBuf,
}

#[derive(Debug, Clone)]
pub(crate) struct FileStore {
    dir: PathBuf,
}

impl FileStore {
    pub fn on_disk(dir: PathBuf) -> Self {
        Self { dir }
    }

    pub fn dir(&self) -> &Path {
        &self.dir
    }

    pub fn path(&self, hash: &str) -> PathBuf {
        self.dir.join(&hash[0..2]).join(&hash[2..4]).join(hash)
    }

    /// The size of a stored content; `None` when it is not there.
    pub async fn size(&self, hash: &str) -> Result<Option<u64>> {
        match tokio::fs::metadata(self.path(hash)).await {
            Ok(found) => Ok(found.is_file().then_some(found.len())),
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(None),
            Err(error) => Err(error).with_context(|| format!("failed to look at blob {hash}")),
        }
    }

    /// Keeps a content that is not there yet.
    pub async fn put(&self, hash: &str, bytes: &[u8]) -> Result<()> {
        if self.size(hash).await?.is_some() {
            return Ok(());
        }
        let path = self.path(hash);
        self.make_room(&path).await?;
        // Write to a temporary name and rename, so a crash mid-write never
        // leaves a truncated blob that later looks complete.
        let staging = path.with_extension(format!("tmp-{}", Uuid::new_v4().simple()));
        let written = async {
            tokio::fs::write(&staging, bytes).await?;
            tokio::fs::rename(&staging, &path).await
        }
        .await;
        if written.is_err() {
            let _ = tokio::fs::remove_file(&staging).await;
        }
        written.with_context(|| format!("failed to write blob {}", path.display()))
    }

    /// Takes a received file over; the file is gone afterwards, whatever happens.
    pub async fn put_file(&self, hash: &str, source: &Path) -> Result<()> {
        let moved = async {
            if self.size(hash).await?.is_none() {
                let path = self.path(hash);
                self.make_room(&path).await?;
                // The same volume, so this is a rename and never a second copy.
                tokio::fs::rename(source, &path)
                    .await
                    .with_context(|| format!("failed to move the upload to {}", path.display()))?;
            }
            Ok(())
        }
        .await;
        let _ = tokio::fs::remove_file(source).await;
        moved
    }

    async fn make_room(&self, path: &Path) -> std::io::Result<()> {
        match path.parent() {
            Some(parent) => tokio::fs::create_dir_all(parent).await,
            None => Ok(()),
        }
    }

    pub async fn read(&self, hash: &str) -> Result<Vec<u8>> {
        tokio::fs::read(self.path(hash))
            .await
            .with_context(|| format!("failed to read blob {hash}"))
    }

    /// At most the first `limit` bytes.
    pub async fn read_start(&self, hash: &str, limit: u64) -> Result<Vec<u8>> {
        let mut bytes = Vec::new();
        self.open(hash).await?.file.take(limit).read_to_end(&mut bytes).await?;
        Ok(bytes)
    }

    /// Opens a content to read it a slice at a time.
    pub async fn open(&self, hash: &str) -> Result<Reading> {
        let file = tokio::fs::File::open(self.path(hash))
            .await
            .with_context(|| format!("failed to read blob {hash}"))?;
        Ok(Reading { file })
    }

    /// Deletes a content; one that is not there is no mistake.
    pub async fn remove(&self, hash: &str) -> Result<()> {
        match tokio::fs::remove_file(self.path(hash)).await {
            Err(error) if error.kind() != std::io::ErrorKind::NotFound => Err(error.into()),
            _ => Ok(()),
        }
    }

    /// Everything that is there, left-overs of a crash included. Files still being received are not.
    pub async fn stored(&self) -> Result<Vec<Stored>> {
        let mut found = Vec::new();
        let mut directories = vec![self.dir.clone()];
        while let Some(directory) = directories.pop() {
            let Ok(mut entries) = tokio::fs::read_dir(&directory).await else {
                continue;
            };
            while let Some(entry) = entries.next_entry().await? {
                let file_type = entry.file_type().await?;
                if file_type.is_dir() && entry.file_name() != crate::STAGING_DIR {
                    directories.push(entry.path());
                } else if file_type.is_file() {
                    let age = entry.metadata().await.and_then(|metadata| metadata.modified()).ok();
                    found.push(Stored {
                        name: entry.file_name().to_string_lossy().into_owned(),
                        age: age.and_then(|modified| modified.elapsed().ok()).unwrap_or_default(),
                        place: entry.path(),
                    });
                }
            }
        }
        Ok(found)
    }

    /// Deletes something [`FileStore::stored`] listed.
    pub async fn discard(&self, stored: &Stored) -> Result<()> {
        Ok(tokio::fs::remove_file(&stored.place).await?)
    }
}

/// A content being read.
pub(crate) struct Reading {
    file: tokio::fs::File,
}

impl Reading {
    /// The next bytes, at most as many as `slice` holds; 0 at the end.
    pub async fn read(&mut self, slice: &mut [u8]) -> std::io::Result<usize> {
        self.file.read(slice).await
    }
}
