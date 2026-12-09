//! The container of a workspace archive: a gzip-compressed tar.
//!
//! Plain tar (ustar, regular files only, names under 100 bytes) keeps an
//! archive readable with any tool (`tar -tzf`), and lets the writer produce it
//! in pieces: a file's bytes are compressed as they are handed over, so a
//! large workspace is never held in memory twice. What goes in it, and what
//! it means, is described in `repomemo_domain::archive`.

use std::collections::BTreeMap;
use std::io::{Read, Write};
use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;

use anyhow::{bail, Context, Result};
use chrono::Utc;
use flate2::{read::GzDecoder, write::GzEncoder, Compression};
use repomemo_domain::{
    ArchiveBlob, ArchiveManifest, ARCHIVE_BLOB_PREFIX, ARCHIVE_DATA_ENTRY, ARCHIVE_FORMAT, ARCHIVE_FORMAT_VERSION,
    ARCHIVE_MANIFEST_ENTRY,
};
use repomemo_storage::StorageEngine;

const BLOCK: usize = 512;
const NAME_BYTES: usize = 100;
/// Entry sizes are written as eleven octal digits.
const MAX_ENTRY_BYTES: u64 = 0o77_777_777_777;

fn octal(value: u64, field: &mut [u8]) {
    // Digits, then a NUL: the field is one byte longer than its digits.
    let digits = field.len() - 1;
    let text = format!("{value:0digits$o}");
    field[..digits].copy_from_slice(&text.as_bytes()[text.len() - digits..]);
    field[digits] = 0;
}

fn header(name: &str, size: u64, modified: i64) -> Result<[u8; BLOCK]> {
    if name.is_empty() || name.len() > NAME_BYTES || !name.is_ascii() {
        bail!("archive entry name {name:?} cannot be written");
    }
    if size > MAX_ENTRY_BYTES {
        bail!("{name} is too large for an archive entry");
    }
    let mut block = [0u8; BLOCK];
    block[..name.len()].copy_from_slice(name.as_bytes());
    octal(0o644, &mut block[100..108]);
    octal(0, &mut block[108..116]);
    octal(0, &mut block[116..124]);
    octal(size, &mut block[124..136]);
    octal(modified.max(0) as u64, &mut block[136..148]);
    block[148..156].fill(b' ');
    block[156] = b'0';
    block[257..263].copy_from_slice(b"ustar\0");
    block[263..265].copy_from_slice(b"00");
    let checksum: u32 = block.iter().map(|byte| u32::from(*byte)).sum();
    let text = format!("{checksum:06o}");
    block[148..154].copy_from_slice(text.as_bytes());
    block[154] = 0;
    block[155] = b' ';
    Ok(block)
}

/// Writes entries one after another and hands back the compressed bytes as
/// they are produced.
pub struct ArchiveEncoder {
    gzip: GzEncoder<Vec<u8>>,
    open: Option<OpenEntry>,
}

struct OpenEntry {
    name: String,
    size: u64,
    written: u64,
}

impl Default for ArchiveEncoder {
    fn default() -> Self {
        Self::new()
    }
}

impl ArchiveEncoder {
    pub fn new() -> Self {
        Self {
            gzip: GzEncoder::new(Vec::new(), Compression::new(6)),
            open: None,
        }
    }

    /// Starts an entry of exactly `size` bytes, to be filled by [`Self::write`].
    pub fn start(&mut self, name: &str, size: u64, modified: i64) -> Result<()> {
        if self.open.is_some() {
            bail!("an archive entry is still open");
        }
        let block = header(name, size, modified)?;
        self.gzip.write_all(&block)?;
        self.open = Some(OpenEntry {
            name: name.to_owned(),
            size,
            written: 0,
        });
        Ok(())
    }

    pub fn write(&mut self, bytes: &[u8]) -> Result<()> {
        let open = self.open.as_mut().context("no archive entry is open")?;
        open.written += bytes.len() as u64;
        if open.written > open.size {
            bail!("{} is longer than the size it was started with", open.name);
        }
        self.gzip.write_all(bytes)?;
        Ok(())
    }

    /// Closes the entry; its bytes must add up to the size it was started with.
    pub fn end(&mut self) -> Result<()> {
        let open = self.open.take().context("no archive entry is open")?;
        if open.written != open.size {
            bail!(
                "{} was started with {} bytes and given {}",
                open.name,
                open.size,
                open.written
            );
        }
        let padding = (BLOCK - (open.size as usize % BLOCK)) % BLOCK;
        self.gzip.write_all(&[0u8; BLOCK][..padding])?;
        Ok(())
    }

    /// A whole entry at once.
    pub fn add(&mut self, name: &str, bytes: &[u8], modified: i64) -> Result<()> {
        self.start(name, bytes.len() as u64, modified)?;
        self.write(bytes)?;
        self.end()
    }

    /// The compressed bytes produced so far, leaving the encoder empty.
    pub fn drain(&mut self) -> Vec<u8> {
        std::mem::take(self.gzip.get_mut())
    }

    /// Ends the archive and returns what has not been drained yet.
    pub fn finish(mut self) -> Result<Vec<u8>> {
        if let Some(open) = &self.open {
            bail!("{} was not finished", open.name);
        }
        self.gzip.write_all(&[0u8; BLOCK * 2])?;
        Ok(self.gzip.finish()?)
    }
}

/// Reads the entries of an archive one at a time, so a large archive is never
/// held whole: each call decompresses only the next entry.
pub struct ArchiveReader<R: Read> {
    decoder: GzDecoder<R>,
    finished: bool,
    /// Headers read so far, files or not.
    headers: u64,
    /// Bytes of entries unpacked so far, kept or read past.
    unpacked: u64,
    /// The most bytes of entries the archive may unpack to in all, once the manifest has said what it holds.
    unpack_limit: Option<u64>,
    /// Set by whoever started the read when its answer is no longer wanted; checked between pieces of an entry.
    cancel: Option<Arc<AtomicBool>>,
}

/// Bytes read from the decoder between two looks at the cancellation flag.
const READ_PIECE: usize = 64 * 1024;

/// The most headers an archive may hold, so a small file of millions of empty entries cannot keep a worker busy.
const MAX_HEADERS: u64 = 1_000_000;

impl<R: Read> ArchiveReader<R> {
    pub fn new(reader: R) -> Self {
        Self {
            decoder: GzDecoder::new(reader),
            finished: false,
            headers: 0,
            unpacked: 0,
            unpack_limit: None,
            cancel: None,
        }
    }

    /// Stops the read, with an error, when `flag` is set: checked before each entry and every 64 KiB inside one.
    pub fn with_cancel(mut self, flag: Arc<AtomicBool>) -> Self {
        self.cancel = Some(flag);
        self
    }

    /// From now on the archive may unpack to `more` bytes of entries at the most; one that goes past is refused
    /// before it is read, so an archive that holds more than its manifest declared cannot keep the server busy.
    pub fn limit_unpacked(&mut self, more: u64) {
        self.unpack_limit = Some(self.unpacked.saturating_add(more));
    }

    fn check_cancel(&self) -> Result<()> {
        if self.cancel.as_ref().is_some_and(|flag| flag.load(Ordering::Relaxed)) {
            bail!("the read was stopped because its answer is no longer wanted");
        }
        Ok(())
    }

    /// Reads `size` bytes of the open entry, in pieces, keeping them when `keep` is set.
    fn take_entry(&mut self, size: u64, keep: bool, name: &str) -> Result<Vec<u8>> {
        let mut bytes = Vec::new();
        let mut remaining = size;
        let mut piece = vec![0u8; READ_PIECE.min(size as usize).max(1)];
        while remaining > 0 {
            self.check_cancel()?;
            let want = (remaining as usize).min(piece.len());
            let got = self
                .decoder
                .read(&mut piece[..want])
                .with_context(|| format!("the archive is damaged inside {name}"))?;
            if got == 0 {
                bail!("the archive ends inside {name}");
            }
            if keep {
                bytes.extend_from_slice(&piece[..got]);
            }
            remaining -= got as u64;
        }
        Ok(bytes)
    }

    /// The next file entry and its bytes, or `None` at the end marker. An
    /// entry larger than `max_entry_bytes` is refused before it is read.
    /// Directories and other non-file entries are skipped.
    pub fn next_entry(&mut self, max_entry_bytes: u64) -> Result<Option<(String, Vec<u8>)>> {
        while !self.finished {
            self.check_cancel()?;
            let mut block = [0u8; BLOCK];
            self.decoder
                .read_exact(&mut block)
                .context("the archive ends before its end marker")?;
            if block.iter().all(|byte| *byte == 0) {
                self.finished = true;
                break;
            }
            self.headers += 1;
            if self.headers > MAX_HEADERS {
                bail!("the archive holds more than {MAX_HEADERS} entries");
            }
            let name_end = block[..NAME_BYTES]
                .iter()
                .position(|byte| *byte == 0)
                .unwrap_or(NAME_BYTES);
            let name = String::from_utf8_lossy(&block[..name_end]).into_owned();
            let size_text = String::from_utf8_lossy(&block[124..135]).into_owned();
            let size = u64::from_str_radix(size_text.trim_matches('\0').trim(), 8)
                .with_context(|| format!("{name} has an unreadable size"))?;
            if size > max_entry_bytes {
                bail!("{name} is larger than the {max_entry_bytes} bytes an entry may have");
            }
            // Every byte of an entry counts, kept or read past, against what the manifest declared.
            self.unpacked = self.unpacked.saturating_add(size);
            if self.unpack_limit.is_some_and(|limit| self.unpacked > limit) {
                bail!("{name} makes the archive unpack to more than its manifest declares");
            }
            let is_file = matches!(block[156], b'0' | 0);
            if !is_file {
                // Not kept: read past, never held.
                self.take_entry(size, false, &name)?;
                let padding = (BLOCK - (size as usize % BLOCK)) % BLOCK;
                let mut padded = [0u8; BLOCK];
                self.decoder.read_exact(&mut padded[..padding])?;
                continue;
            }
            // Grown as the bytes arrive, so a header that claims more than
            // the archive holds costs nothing.
            let bytes = self.take_entry(size, true, &name)?;
            let padding = (BLOCK - (size as usize % BLOCK)) % BLOCK;
            let mut skipped = [0u8; BLOCK];
            self.decoder.read_exact(&mut skipped[..padding])?;
            return Ok(Some((name, bytes)));
        }
        Ok(None)
    }
}

/// Reads every entry of an archive, refusing one larger than `max_entry_bytes`.
pub fn read_archive_entries<R: Read>(reader: R, max_entry_bytes: u64) -> Result<Vec<(String, Vec<u8>)>> {
    let mut reader = ArchiveReader::new(reader);
    let mut entries = Vec::new();
    while let Some(entry) = reader.next_entry(max_entry_bytes)? {
        entries.push(entry);
    }
    Ok(entries)
}

/// Bytes of a stored file handed to the compressor at a time.
const SLICE_BYTES: usize = 256 * 1024;

/// Writes a workspace as an archive file (V0.2.50), for the desktop app's local workspace to be
/// imported on a server. It is the format the server's export streams
/// (`GET /v1/workspaces/{id}/export`): the same manifest, `workspace.json` and `blobs/<hash>`
/// entries, so the server's import reads it like any other archive.
///
/// The file is written under another name and moved into place when whole, so a failure leaves
/// no archive that only looks complete. An archive that cannot hold every stored file is not
/// written at all.
pub async fn write_workspace_archive(
    storage: &StorageEngine,
    workspace_id: &str,
    app_version: &str,
    destination: &Path,
) -> Result<ArchiveManifest> {
    let data = storage.export_workspace_data(workspace_id).await?;

    // The distinct stored files with their sizes on disk.
    let mut sizes: BTreeMap<String, u64> = BTreeMap::new();
    let mut missing = Vec::new();
    for (hash, name) in data.stored_files() {
        if sizes.contains_key(hash) {
            continue;
        }
        match tokio::fs::metadata(storage.blob_path_for_hash(hash)).await {
            Ok(metadata) if metadata.is_file() => {
                sizes.insert(hash.to_owned(), metadata.len());
            }
            _ => missing.push(name),
        }
    }
    if let Some(first) = missing.first() {
        bail!(
            "{} file(s) of this workspace have no stored content, so it cannot be exported whole (first: {first}).",
            missing.len()
        );
    }
    let blobs: Vec<ArchiveBlob> = sizes
        .into_iter()
        .map(|(hash, size_bytes)| ArchiveBlob { hash, size_bytes })
        .collect();

    let data_bytes = serde_json::to_vec_pretty(&data)?;
    let manifest = ArchiveManifest {
        format: ARCHIVE_FORMAT.to_owned(),
        format_version: ARCHIVE_FORMAT_VERSION,
        created_at: Utc::now().to_rfc3339(),
        app_version: app_version.to_owned(),
        workspace_name: data.workspace.name.clone(),
        counts: data.counts(blobs.len() as u64),
        data_sha256: StorageEngine::content_hash(&data_bytes),
        data_bytes: data_bytes.len() as u64,
        blobs,
    };
    let manifest_bytes = serde_json::to_vec_pretty(&manifest)?;

    let partial = destination.with_extension("part");
    let written = write_entries(storage, &manifest, &manifest_bytes, &data_bytes, &partial).await;
    match written {
        Ok(()) => std::fs::rename(&partial, destination)
            .with_context(|| format!("the archive could not be moved to {}", destination.display()))?,
        Err(error) => {
            let _ = std::fs::remove_file(&partial);
            return Err(error);
        }
    }
    Ok(manifest)
}

async fn write_entries(
    storage: &StorageEngine,
    manifest: &ArchiveManifest,
    manifest_bytes: &[u8],
    data_bytes: &[u8],
    path: &Path,
) -> Result<()> {
    let mut file = std::fs::File::create(path).with_context(|| format!("{} could not be created", path.display()))?;
    let now = Utc::now().timestamp();
    let mut encoder = ArchiveEncoder::new();
    encoder.add(ARCHIVE_MANIFEST_ENTRY, manifest_bytes, now)?;
    encoder.add(ARCHIVE_DATA_ENTRY, data_bytes, now)?;
    file.write_all(&encoder.drain())?;
    for blob in &manifest.blobs {
        let bytes = storage.read_blob(&blob.hash).await?;
        if bytes.len() as u64 != blob.size_bytes {
            bail!("the stored file {} changed while it was exported", blob.hash);
        }
        encoder.start(&format!("{ARCHIVE_BLOB_PREFIX}{}", blob.hash), blob.size_bytes, now)?;
        for slice in bytes.chunks(SLICE_BYTES) {
            encoder.write(slice)?;
            file.write_all(&encoder.drain())?;
        }
        encoder.end()?;
    }
    file.write_all(&encoder.finish()?)?;
    file.flush()?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn checksum_of(block: &[u8; BLOCK]) -> u32 {
        block
            .iter()
            .enumerate()
            .map(|(index, byte)| {
                if (148..156).contains(&index) {
                    32
                } else {
                    u32::from(*byte)
                }
            })
            .sum()
    }

    #[test]
    fn a_header_is_a_valid_ustar_block() {
        let block = header("blobs/abc", 1234, 1_700_000_000).unwrap();
        assert_eq!(&block[257..262], b"ustar");
        let stored = u32::from_str_radix(String::from_utf8_lossy(&block[148..154]).as_ref(), 8).unwrap();
        assert_eq!(stored, checksum_of(&block));
        assert_eq!(&block[124..135], b"00000002322");
    }

    #[test]
    fn names_that_cannot_be_written_are_refused() {
        assert!(header("", 0, 0).is_err());
        assert!(header(&"a".repeat(101), 0, 0).is_err());
        assert!(header("tëst", 0, 0).is_err());
        assert!(header("big", MAX_ENTRY_BYTES + 1, 0).is_err());
    }

    #[test]
    fn entries_round_trip_in_pieces_and_whole() {
        let mut encoder = ArchiveEncoder::new();
        encoder.add("manifest.json", b"{\"a\":1}", 0).unwrap();
        encoder.start("blobs/one", 1000, 0).unwrap();
        let mut compressed = Vec::new();
        for chunk in [vec![7u8; 400], vec![9u8; 600]] {
            encoder.write(&chunk).unwrap();
            compressed.extend(encoder.drain());
        }
        encoder.end().unwrap();
        encoder.add("empty", b"", 0).unwrap();
        compressed.extend(encoder.finish().unwrap());

        let entries = read_archive_entries(compressed.as_slice(), 10_000).unwrap();
        let names = entries.iter().map(|(name, _)| name.as_str()).collect::<Vec<_>>();
        assert_eq!(names, ["manifest.json", "blobs/one", "empty"]);
        assert_eq!(entries[0].1, b"{\"a\":1}");
        assert_eq!(entries[1].1.len(), 1000);
        assert_eq!(entries[1].1[399], 7);
        assert_eq!(entries[1].1[400], 9);
        assert!(entries[2].1.is_empty());
    }

    #[test]
    fn an_entry_must_have_the_size_it_started_with() {
        let mut encoder = ArchiveEncoder::new();
        encoder.start("short", 10, 0).unwrap();
        encoder.write(b"12345").unwrap();
        assert!(encoder.end().is_err());

        let mut encoder = ArchiveEncoder::new();
        encoder.start("long", 2, 0).unwrap();
        assert!(encoder.write(b"123").is_err());
    }

    #[test]
    fn an_archive_that_unpacks_past_its_limit_or_is_cancelled_is_refused() {
        let mut encoder = ArchiveEncoder::new();
        encoder.add("manifest.json", b"{}", 0).unwrap();
        encoder.add("blobs/one", &vec![1u8; 5000], 0).unwrap();
        encoder.add("blobs/two", &vec![2u8; 5000], 0).unwrap();
        let bytes = encoder.finish().unwrap();

        let mut reader = ArchiveReader::new(bytes.as_slice());
        assert!(reader.next_entry(10_000).unwrap().is_some());
        reader.limit_unpacked(5_100);
        assert!(reader.next_entry(10_000).unwrap().is_some());
        let refused = reader.next_entry(10_000).unwrap_err().to_string();
        assert!(refused.contains("blobs/two"), "{refused}");

        let flag = Arc::new(AtomicBool::new(false));
        let mut reader = ArchiveReader::new(bytes.as_slice()).with_cancel(flag.clone());
        assert!(reader.next_entry(10_000).unwrap().is_some());
        flag.store(true, Ordering::Relaxed);
        assert!(reader.next_entry(10_000).is_err());
    }

    #[test]
    fn a_truncated_archive_is_refused_and_so_is_an_oversized_entry() {
        let mut encoder = ArchiveEncoder::new();
        encoder.add("data", &vec![1u8; 5000], 0).unwrap();
        let bytes = encoder.finish().unwrap();
        assert!(read_archive_entries(&bytes[..bytes.len() / 2], 10_000).is_err());
        assert!(read_archive_entries(bytes.as_slice(), 100).is_err());
        assert!(read_archive_entries(bytes.as_slice(), 10_000).is_ok());
    }
}
