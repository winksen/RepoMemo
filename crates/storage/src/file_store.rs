//! Where the content of files is kept (V0.12.146): each under the SHA-256 of its bytes, written whole or not at all and never
//! changed. Everything that stores, reads or deletes content goes through [`FileStore`]. It is the disk, and a bucket of an object
//! store besides when the operator gives one (V0.12.147): new content goes to the bucket and what is on the disk is still read, so a
//! server can change over, or a backup be restored, without a stop. On the disk a file that shrinks by a tenth or more is compressed,
//! as `<hash>.gz` (V0.12.149); in a bucket all are as they are, so the store can check them against their hash. The `blobs` table says which contents there are; this only holds
//! them.

use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

use anyhow::{Context, Result};
use sha2::{Digest, Sha256};
use tokio::io::AsyncReadExt;
use uuid::Uuid;

use crate::bucket::{Bucket, BucketConfig, Content};

/// The file of the data folder that names the environment's part of the bucket. A restored environment has none, so it starts a part
/// of its own and never deletes what another still needs.
const BUCKET_PART_FILE: &str = "bucket-part";

/// The ending of a compressed file.
const PACKED: &str = "gz";
/// Smaller files take one block of the disk either way.
const PACK_FROM_BYTES: u64 = 4097;
/// shortcut: a compressed file is unpacked in memory, so larger ones stay as they are; stream them when text that large is common.
const PACK_UP_TO_BYTES: u64 = 64 * 1024 * 1024;
/// How much of a file is tried before all of it is compressed.
const PACK_TRIAL_BYTES: usize = 64 * 1024;

/// The compressed form of a content, when it saves a tenth or more.
fn packed(bytes: &[u8]) -> Option<Vec<u8>> {
    let pack = |bytes: &[u8]| {
        let mut encoder = flate2::write::GzEncoder::new(Vec::new(), flate2::Compression::default());
        std::io::Write::write_all(&mut encoder, bytes).ok()?;
        encoder
            .finish()
            .ok()
            .filter(|packed| packed.len() <= bytes.len() / 10 * 9)
    };
    if !(PACK_FROM_BYTES..=PACK_UP_TO_BYTES).contains(&(bytes.len() as u64)) {
        return None;
    }
    pack(&bytes[..bytes.len().min(PACK_TRIAL_BYTES)])?;
    pack(bytes)
}

/// Unpacks a compressed file, or its first bytes.
fn unpacked(path: &Path, limit: Option<u64>) -> std::io::Result<Vec<u8>> {
    let mut bytes = Vec::new();
    let file = std::io::BufReader::new(std::fs::File::open(path)?);
    std::io::Read::read_to_end(
        &mut std::io::Read::take(flate2::read::GzDecoder::new(file), limit.unwrap_or(u64::MAX)),
        &mut bytes,
    )?;
    Ok(bytes)
}

/// The size of what a compressed file holds: its last four bytes say it.
fn unpacked_size(path: &Path) -> std::io::Result<u64> {
    use std::io::{Read, Seek, SeekFrom};
    let mut file = std::fs::File::open(path)?;
    file.seek(SeekFrom::End(-4))?;
    let mut size = [0; 4];
    file.read_exact(&mut size)?;
    Ok(u32::from_le_bytes(size).into())
}

/// The hash a name in the files folder stands for; `None` for what is not a stored file.
pub(crate) fn hash_of(name: &str) -> Option<&str> {
    let hash = name.strip_suffix(".gz").unwrap_or(name);
    (!hash.contains('.')).then_some(hash)
}

/// One stored thing as the disk names it, for the sweep of what nothing refers to.
pub(crate) struct Stored {
    pub name: String,
    pub age: std::time::Duration,
    place: PathBuf,
}

#[derive(Debug, Clone)]
pub(crate) struct FileStore {
    dir: PathBuf,
    bucket: Option<Bucket>,
    moving: Arc<Mutex<FileMove>>,
}

/// How far the move of the files to where new ones go is (V0.12.148).
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct FileMove {
    pub moved: u64,
    /// Files still to move; 0 once all are there.
    pub left: u64,
    /// Files that stay where they are because their content is not what their name says.
    pub damaged: u64,
}

impl FileStore {
    pub async fn open(dir: PathBuf, data_dir: &Path, bucket: Option<BucketConfig>) -> Result<Self> {
        let bucket = match bucket {
            Some(config) => {
                let bucket = Bucket::new(config, bucket_part(&data_dir.join(BUCKET_PART_FILE)).await?)?;
                bucket.check().await?;
                Some(bucket)
            }
            None => None,
        };
        Ok(Self {
            dir,
            bucket,
            moving: Arc::default(),
        })
    }

    /// Whether some of the files may be in a bucket.
    pub fn has_bucket(&self) -> bool {
        self.bucket.is_some()
    }

    /// Where the bucket is, whether new files go there, and how far moving the others is.
    pub fn state(&self) -> Option<(&str, bool, FileMove)> {
        let bucket = self.bucket.as_ref()?;
        Some((bucket.url(), bucket.takes_new(), self.moving(|moving| moving.clone())))
    }

    fn moving<R>(&self, change: impl FnOnce(&mut FileMove) -> R) -> R {
        change(&mut self.moving.lock().unwrap_or_else(|poisoned| poisoned.into_inner()))
    }

    /// The bucket when new content goes there.
    fn target(&self) -> Option<&Bucket> {
        self.bucket.as_ref().filter(|bucket| bucket.takes_new())
    }

    pub fn dir(&self) -> &Path {
        &self.dir
    }

    pub fn path(&self, hash: &str) -> PathBuf {
        self.dir.join(&hash[0..2]).join(&hash[2..4]).join(hash)
    }

    /// The size of a stored content; `None` when it is not there.
    pub async fn size(&self, hash: &str) -> Result<Option<u64>> {
        let found = match (self.size_on_disk(hash).await?, &self.bucket) {
            (None, Some(bucket)) => bucket.size(hash).await?,
            (found, _) => return Ok(found),
        };
        // One that was moved to the disk between the two looks.
        Ok(found.or(self.size_on_disk(hash).await?))
    }

    async fn size_on_disk(&self, hash: &str) -> Result<Option<u64>> {
        let path = self.path(hash);
        let found = match tokio::fs::metadata(&path).await {
            Ok(found) => Ok(found.is_file().then_some(found.len())),
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
                tokio::task::spawn_blocking(move || unpacked_size(&path.with_extension(PACKED)).map(Some)).await?
            }
            Err(error) => Err(error),
        };
        match found {
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(None),
            found => found.with_context(|| format!("failed to look at blob {hash}")),
        }
    }

    /// Keeps a content that is not there yet.
    pub async fn put(&self, hash: &str, bytes: &[u8]) -> Result<()> {
        if self.size(hash).await?.is_some() {
            return Ok(());
        }
        if let Some(bucket) = self.target() {
            return bucket.put(hash, Content::Bytes(bytes)).await;
        }
        let owned = bytes.to_vec();
        let packed = tokio::task::spawn_blocking(move || packed(&owned)).await?;
        self.write(hash, packed.as_deref(), bytes).await
    }

    /// Writes a content to the disk, compressed when that form is given.
    async fn write(&self, hash: &str, packed: Option<&[u8]>, plain: &[u8]) -> Result<()> {
        let mut path = self.path(hash);
        if packed.is_some() {
            path.set_extension(PACKED);
        }
        let bytes = packed.unwrap_or(plain);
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
            if self.size(hash).await?.is_some() {
                return Ok(());
            }
            if let Some(bucket) = self.target() {
                bucket.put(hash, Content::File(source)).await?;
                return Ok(());
            }
            self.take_over(hash, source).await
        }
        .await;
        let _ = tokio::fs::remove_file(source).await;
        moved
    }

    /// Puts a received file in its place on the disk.
    async fn take_over(&self, hash: &str, source: &Path) -> Result<()> {
        let received = source.to_path_buf();
        let packed = tokio::task::spawn_blocking(move || -> std::io::Result<_> {
            let size = std::fs::metadata(&received)?.len();
            if !(PACK_FROM_BYTES..=PACK_UP_TO_BYTES).contains(&size) {
                return Ok(None);
            }
            Ok(packed(&std::fs::read(&received)?))
        })
        .await??;
        if packed.is_some() {
            return self.write(hash, packed.as_deref(), &[]).await;
        }
        let path = self.path(hash);
        self.make_room(&path).await?;
        // The same volume, so this is a rename and never a second copy.
        tokio::fs::rename(source, &path)
            .await
            .with_context(|| format!("failed to move the upload to {}", path.display()))
    }

    async fn make_room(&self, path: &Path) -> std::io::Result<()> {
        match path.parent() {
            Some(parent) => tokio::fs::create_dir_all(parent).await,
            None => Ok(()),
        }
    }

    pub async fn read(&self, hash: &str) -> Result<Vec<u8>> {
        let mut reading = self.open_content(hash).await?;
        let mut bytes = Vec::new();
        while let Some(piece) = reading.next().await? {
            bytes.extend_from_slice(&piece);
        }
        Ok(bytes)
    }

    /// At most the first `limit` bytes.
    pub async fn read_start(&self, hash: &str, limit: u64) -> Result<Vec<u8>> {
        let mut reading = self.open_first(hash, Some(limit)).await?;
        let mut bytes = Vec::new();
        while let Some(piece) = reading.next().await? {
            bytes.extend_from_slice(&piece);
            if bytes.len() as u64 >= limit {
                bytes.truncate(limit as usize);
                break;
            }
        }
        Ok(bytes)
    }

    /// Opens a content to read it a piece at a time.
    pub async fn open_content(&self, hash: &str) -> Result<Reading> {
        self.open_first(hash, None).await
    }

    async fn open_first(&self, hash: &str, limit: Option<u64>) -> Result<Reading> {
        let missing = match (self.open_on_disk(hash, limit).await, &self.bucket) {
            (Ok(found), _) => return Ok(found),
            (Err(error), None) => error,
            (Err(error), Some(bucket)) => match bucket.get(hash, limit).await? {
                Some(answer) => return Ok(Reading::Bucket(answer)),
                // One that was moved to the disk between the two looks.
                None => match self.open_on_disk(hash, limit).await {
                    Ok(found) => return Ok(found),
                    Err(_) => error,
                },
            },
        };
        Err(missing).with_context(|| format!("failed to read blob {hash}"))
    }

    async fn open_on_disk(&self, hash: &str, limit: Option<u64>) -> std::io::Result<Reading> {
        let path = self.path(hash);
        match tokio::fs::File::open(&path).await {
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
                let packed = path.with_extension(PACKED);
                let bytes = tokio::task::spawn_blocking(move || unpacked(&packed, limit)).await??;
                Ok(Reading::Unpacked(Some(bytes)))
            }
            opened => opened.map(Reading::Disk),
        }
    }

    async fn remove_on_disk(&self, hash: &str) -> std::io::Result<()> {
        let path = self.path(hash);
        for path in [path.with_extension(PACKED), path] {
            match tokio::fs::remove_file(path).await {
                Err(error) if error.kind() != std::io::ErrorKind::NotFound => return Err(error),
                _ => {}
            }
        }
        Ok(())
    }

    /// Deletes a content; one that is not there is no mistake.
    pub async fn remove(&self, hash: &str) -> Result<()> {
        self.remove_on_disk(hash).await?;
        match &self.bucket {
            Some(bucket) => bucket.remove(hash).await,
            None => Ok(()),
        }
    }

    /// Everything on the disk, left-overs of a crash included. Files still being received are not. A bucket has no left-overs: an
    /// object is there whole or not at all, and its row is written first.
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

impl crate::StorageEngine {
    /// Where the bucket is, whether new files go there, and how far moving the others is; `None` without a bucket.
    pub fn bucket_state(&self) -> Option<(&str, bool, FileMove)> {
        self.files.state()
    }

    /// Moves the files that are not where new ones go: from the disk to the bucket, or back when it is being left (V0.12.148).
    /// Each is copied, checked against its hash and only then deleted where it was, so all of them can be read all the time, and a
    /// stop loses nothing. Fails when the bucket or the disk does; what was moved stays moved.
    pub async fn move_files(&self) -> Result<FileMove> {
        let Some(bucket) = &self.files.bucket else {
            return Ok(FileMove::default());
        };
        let to_disk = !bucket.takes_new();
        let waiting: Vec<String> = if to_disk {
            let mut names = Vec::new();
            loop {
                let page = self
                    .stored_files_after(names.last().map_or("", String::as_str), 1000)
                    .await?;
                if page.is_empty() {
                    break;
                }
                names.extend(page.into_iter().map(|(hash, _)| hash));
            }
            names
        } else {
            // Anything else is what a crash left; the sweep deletes it.
            let there = self.files.stored().await?;
            let hashes = there.iter().filter_map(|stored| hash_of(&stored.name));
            hashes.filter(|hash| is_hash(hash)).map(str::to_owned).collect()
        };
        self.files.moving(|moving| {
            *moving = FileMove {
                left: waiting.len() as u64,
                ..FileMove::default()
            };
        });
        for hash in waiting {
            let outcome = if to_disk {
                self.move_to_disk(bucket, &hash).await
            } else {
                self.move_to_bucket(bucket, &hash).await
            };
            let outcome = outcome.with_context(|| format!("the file {hash} could not be moved"))?;
            self.files.moving(|moving| {
                moving.left -= 1;
                match outcome {
                    Moved::Yes => moving.moved += 1,
                    Moved::Damaged => moving.damaged += 1,
                    Moved::NotNeeded => {}
                }
            });
        }
        Ok(self.files.moving(|moving| moving.clone()))
    }

    async fn move_to_bucket(&self, bucket: &Bucket, hash: &str) -> Result<Moved> {
        let mut reading = match self.files.open_on_disk(hash, None).await {
            // Deleted since it was listed.
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(Moved::NotNeeded),
            opened => opened?,
        };
        let whole = match &mut reading {
            Reading::Unpacked(bytes) => bytes.take(),
            _ => None,
        };
        let mut digest = Sha256::new();
        digest.update(whole.as_deref().unwrap_or_default());
        while let Some(piece) = reading.next().await? {
            digest.update(&piece);
        }
        if hex::encode(digest.finalize()) != hash {
            return Ok(Moved::Damaged);
        }
        if bucket.size(hash).await?.is_none() {
            let path = self.files.path(hash);
            let content = whole.as_deref().map_or(Content::File(&path), Content::Bytes);
            bucket.put(hash, content).await?;
        }
        // The collection of unused files may have deleted it meanwhile; it does not take one that has a row.
        let _guard = self.blob_lock.lock().await;
        if !self.blob_exists(hash).await? {
            bucket.remove(hash).await?;
        }
        self.files.remove_on_disk(hash).await?;
        Ok(Moved::Yes)
    }

    async fn move_to_disk(&self, bucket: &Bucket, hash: &str) -> Result<Moved> {
        if self.files.size_on_disk(hash).await?.is_none() {
            let Some(answer) = bucket.get(hash, None).await? else {
                return Ok(Moved::NotNeeded);
            };
            let mut reading = Reading::Bucket(answer);
            let mut received = self.begin_staged_blob().await?;
            while let Some(piece) = reading.next().await? {
                received.write(&piece).await?;
            }
            let received = received.finish().await?;
            if received.content_hash != hash {
                return Ok(Moved::Damaged);
            }
            self.files.take_over(hash, received.path()).await?;
        }
        let _guard = self.blob_lock.lock().await;
        if !self.blob_exists(hash).await? {
            self.files.remove(hash).await?;
        }
        bucket.remove(hash).await?;
        Ok(Moved::Yes)
    }
}

enum Moved {
    Yes,
    NotNeeded,
    Damaged,
}

fn is_hash(name: &str) -> bool {
    name.len() == 64 && name.bytes().all(|byte| byte.is_ascii_hexdigit())
}

/// What names this environment's part of the bucket, made the first time.
async fn bucket_part(file: &Path) -> Result<String> {
    if let Ok(kept) = tokio::fs::read_to_string(file).await {
        let kept = kept.trim();
        if kept.is_empty()
            || !kept
                .chars()
                .all(|character| character.is_ascii_alphanumeric() || character == '-')
        {
            anyhow::bail!("{} does not name a part of the bucket", file.display());
        }
        return Ok(kept.to_owned());
    }
    let part = format!("repomemo-{}", Uuid::new_v4().simple());
    tokio::fs::write(file, &part)
        .await
        .with_context(|| format!("failed to write {}", file.display()))?;
    Ok(part)
}

/// How much of a file is read at once.
const PIECE_BYTES: usize = 256 * 1024;

/// A content being read.
pub(crate) enum Reading {
    Disk(tokio::fs::File),
    /// What a compressed file holds, once.
    Unpacked(Option<Vec<u8>>),
    Bucket(reqwest::Response),
}

impl Reading {
    /// The next piece; `None` at the end.
    pub async fn next(&mut self) -> Result<Option<Vec<u8>>> {
        match self {
            Self::Disk(file) => {
                let mut piece = vec![0; PIECE_BYTES];
                let read = file.read(&mut piece).await?;
                piece.truncate(read);
                Ok((read > 0).then_some(piece))
            }
            Self::Unpacked(bytes) => Ok(bytes.take()),
            Self::Bucket(answer) => Ok(answer.chunk().await?.map(|piece| piece.to_vec())),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::bucket::tests::{config, object_store};

    #[tokio::test]
    async fn text_is_compressed_on_the_disk_and_read_as_it_was() {
        let folder = std::env::temp_dir().join(format!("repomemo-packed-{}", Uuid::new_v4()));
        let store = FileStore::open(folder.join("blobs"), &folder, None).await.unwrap();
        let source = "fn main() { println!(\"hello\"); }\n".repeat(4000).into_bytes();
        // Noise does not shrink, and a small file takes one block anyway.
        let noise: Vec<u8> = (0..200u32)
            .flat_map(|number| Sha256::digest(number.to_le_bytes()))
            .collect();
        let small = b"a".repeat(4096);
        tokio::fs::create_dir_all(&folder).await.unwrap();
        for (bytes, shrinks) in [(&source, true), (&noise, false), (&small, false)] {
            let hash = crate::StorageEngine::content_hash(bytes);
            for received in [false, true] {
                if received {
                    let upload = folder.join("upload.part");
                    tokio::fs::write(&upload, bytes).await.unwrap();
                    store.put_file(&hash, &upload).await.unwrap();
                    assert!(!upload.exists());
                } else {
                    store.put(&hash, bytes).await.unwrap();
                }
                let stored = store.stored().await.unwrap().remove(0);
                assert_eq!(
                    (hash_of(&stored.name), stored.name.ends_with(".gz")),
                    (Some(hash.as_str()), shrinks)
                );
                let taken = std::fs::metadata(&stored.place).unwrap().len();
                assert!(if shrinks {
                    taken < 4096
                } else {
                    taken == bytes.len() as u64
                });
                assert_eq!(store.size(&hash).await.unwrap(), Some(bytes.len() as u64));
                assert_eq!(&store.read(&hash).await.unwrap(), bytes);
                assert_eq!(store.read_start(&hash, 10).await.unwrap(), &bytes[..10]);
                store.remove(&hash).await.unwrap();
                assert_eq!(store.size(&hash).await.unwrap(), None);
            }
        }
        let _ = tokio::fs::remove_dir_all(folder).await;
    }

    #[tokio::test]
    async fn files_go_to_the_bucket_and_those_on_the_disk_are_still_read() {
        let folder = std::env::temp_dir().join(format!("repomemo-bucket-{}", Uuid::new_v4()));
        let files = folder.join("blobs");
        tokio::fs::create_dir_all(&files).await.unwrap();
        let hash = |bytes: &[u8]| crate::StorageEngine::content_hash(bytes);
        let (old, new, received) = (b"on the disk", b"in the bucket", b"received");
        let disk = FileStore::open(files.clone(), &folder, None).await.unwrap();
        disk.put(&hash(old), old).await.unwrap();

        let (url, objects) = object_store().await;
        let store = FileStore::open(files.clone(), &folder, Some(config(url.clone())))
            .await
            .unwrap();
        assert!(objects.lock().unwrap().is_empty(), "the check leaves nothing behind");
        store.put(&hash(new), new).await.unwrap();
        let upload = folder.join("upload.part");
        tokio::fs::write(&upload, received).await.unwrap();
        store.put_file(&hash(received), &upload).await.unwrap();
        assert!(!upload.exists());
        assert_eq!(objects.lock().unwrap().len(), 2);
        assert!(!store.path(&hash(new)).exists());

        for bytes in [&old[..], new, received] {
            assert_eq!(store.read(&hash(bytes)).await.unwrap(), bytes);
            assert_eq!(store.size(&hash(bytes)).await.unwrap(), Some(bytes.len() as u64));
            assert_eq!(store.read_start(&hash(bytes), 4).await.unwrap(), &bytes[..4]);
        }
        assert!(store.read(&hash(b"nothing")).await.is_err());

        // Opened again, it finds its part of the bucket; on the way back to the disk it only reads there.
        let mut back = config(url.clone());
        back.leaving = true;
        let store = FileStore::open(files, &folder, Some(back)).await.unwrap();
        store.put(&hash(b"later"), b"later").await.unwrap();
        assert!(store.path(&hash(b"later")).exists());
        assert_eq!(store.read(&hash(new)).await.unwrap(), new);
        store.remove(&hash(new)).await.unwrap();
        store.remove(&hash(old)).await.unwrap();
        assert_eq!(store.size(&hash(new)).await.unwrap(), None);
        assert_eq!(objects.lock().unwrap().len(), 1);

        let mut wrong = config(url.clone());
        wrong.region = "elsewhere".into();
        let refused = FileStore::open(folder.join("blobs"), &folder, Some(wrong))
            .await
            .unwrap_err();
        assert!(
            format!("{refused:#}").contains("AccessDenied; check the two keys"),
            "{refused:#}"
        );
        let _ = tokio::fs::remove_dir_all(folder).await;
    }

    crate::tests_postgres::on_both! {
        async fn files_move_to_the_bucket_and_back(storage) {
            crate::tests_postgres::person_workspace_file(storage, "guide.md").await;
            let hash = crate::StorageEngine::content_hash(b"guide.md");
            let gone = crate::StorageEngine::content_hash(b"no row names it");
            storage.files.put(&gone, b"no row names it").await.unwrap();
            let bent = "ab".repeat(32);
            storage.files.put(&bent, b"other bytes").await.unwrap();
            let (dir, data) = (storage.files.dir.clone(), storage.data_dir().to_path_buf());
            let (url, objects) = object_store().await;
            let on = |leaving| {
                let mut storage = storage.clone();
                let (dir, data, mut bucket) = (dir.clone(), data.clone(), config(url.clone()));
                bucket.leaving = leaving;
                async move {
                    storage.files = FileStore::open(dir, &data, Some(bucket)).await.unwrap();
                    storage
                }
            };

            let there = on(false).await;
            let moved = there.move_files().await.unwrap();
            assert_eq!((moved.moved, moved.left, moved.damaged), (2, 0, 1));
            assert_eq!(objects.lock().unwrap().len(), 1, "only the one a row names");
            assert!(!there.files.path(&hash).exists() && there.files.path(&bent).exists());
            assert_eq!(there.read_blob(&hash).await.unwrap(), b"guide.md");
            assert_eq!(there.move_files().await.unwrap().moved, 0);

            let back = on(true).await;
            assert_eq!(back.move_files().await.unwrap().moved, 1);
            assert!(objects.lock().unwrap().is_empty() && back.files.path(&hash).exists());
            assert_eq!(back.read_blob(&hash).await.unwrap(), b"guide.md");
        }
    }
}
