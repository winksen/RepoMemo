//! Encryption of backups (roadmap O6a, decision 14).
//!
//! A backup holds the database, the stored files and the key to the secrets
//! inside the database, so a copy of it is as sensitive as the data folder.
//! When `REPOMEMO_BACKUP_KEY` is set, every file of a backup is sealed with
//! AES-256-GCM before it is written, and only the manifest stays readable.
//!
//! * **The key** is derived from the operator's passphrase with PBKDF2-HMAC-
//!   SHA-256 and a random salt kept in the manifest. The passphrase itself is
//!   never stored anywhere in a backup. The manifest also keeps a check value
//!   (an HMAC of a fixed text under the derived key), so a wrong passphrase is
//!   recognised before anything is read or written.
//! * **Files are sealed in chunks** of 64 KiB, so a large file never sits in
//!   memory. Each chunk has its own nonce (a random eight bytes per file and a
//!   counter) and is bound to the file's header and to whether it is the last
//!   one, so a chunk cannot be moved, repeated or dropped from the end without
//!   the file failing to open.
//! * **A passphrase can be changed** (V0.3.24): new backups use `REPOMEMO_BACKUP_KEY`, backups made with the one
//!   before stay readable while it is kept as `REPOMEMO_BACKUP_KEY_PREVIOUS`, and a backup can be sealed again
//!   with the new one (`BackupCipher::reseal_file`, a chunk at a time).
//! * **Format 2 (V0.11.241, audit SA-22)** binds each file to its place: the additional data of every chunk holds the
//!   header, the last-chunk flag, the backup's name and the file's path in the backup, so a file taken from another
//!   backup, or moved inside this one, does not open. Every backup has a salt of its own (so a sealed file is no
//!   longer shared with the backup before), the manifest carries a MAC under a key derived from the backup key, and
//!   the iteration count must be one this server knows. **Format 1** files (made before) still open, without the
//!   binding: that reader is legacy, and sealing a backup again writes format 2.

use std::fs::File;
use std::io::{BufWriter, Read, Write};
use std::num::NonZeroU32;
use std::path::Path;

use anyhow::{anyhow, bail, Context, Result};
use ring::aead::{Aad, LessSafeKey, Nonce, UnboundKey, AES_256_GCM, NONCE_LEN};
use ring::rand::{SecureRandom, SystemRandom};
use ring::{hmac, pbkdf2};
use serde::{Deserialize, Serialize};

/// Shortest passphrase accepted.
pub(crate) const MIN_KEY_CHARS: usize = 16;
/// The suffix of a sealed file.
pub(crate) const SEALED_SUFFIX: &str = ".enc";
const ITERATIONS: u32 = 600_000;
const SALT_BYTES: usize = 16;
const CHUNK_BYTES: usize = 64 * 1024;
const TAG_BYTES: usize = 16;
const MAGIC: &[u8; 4] = b"RMBK";
/// The format written now.
const FORMAT_VERSION: u8 = 2;
/// The format of files made before V0.11.241: no place in the additional data. Kept for reading only.
const LEGACY_FORMAT_VERSION: u8 = 1;
/// The iteration counts a backup may name. The count is read from a file someone may have edited, so it is not trusted.
const KNOWN_ITERATIONS: [u32; 1] = [ITERATIONS];
const PREFIX_BYTES: usize = NONCE_LEN - 4;
const HEADER_BYTES: usize = MAGIC.len() + 1 + PREFIX_BYTES;
const CHECK_TEXT: &[u8] = b"repomemo backup key check v1";
const MANIFEST_LABEL: &[u8] = b"repomemo backup manifest mac v2";

/// What a backup's manifest says about how it was sealed. Nothing in it can
/// open the backup.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct BackupEncryption {
    pub cipher: String,
    pub kdf: String,
    pub iterations: u32,
    /// Hex.
    pub salt: String,
    /// Hex: an HMAC of a fixed text under the derived key.
    pub key_check: String,
    pub chunk_bytes: u32,
    /// The format the files were sealed in: 1 before V0.11.241 (absent), 2 since.
    #[serde(default = "legacy_format")]
    pub format: u8,
    /// Hex: the SHA-256 of the backup's list of files and their hashes. Format 2 only.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub files_digest: Option<String>,
    /// Hex: an HMAC of the manifest's fields, under a key derived from the backup key. Format 2 only.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub manifest_mac: Option<String>,
}

fn legacy_format() -> u8 {
    LEGACY_FORMAT_VERSION
}

/// Why a passphrase could not be used.
#[derive(Debug)]
pub(crate) enum KeyError {
    /// It is not the passphrase the backup was made with.
    Mismatch,
    Unusable(String),
}

impl std::fmt::Display for KeyError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Mismatch => f.write_str(
                "This backup was made with a different key than REPOMEMO_BACKUP_KEY (or REPOMEMO_BACKUP_KEY_PREVIOUS), so nothing was restored.",
            ),
            Self::Unusable(reason) => f.write_str(reason),
        }
    }
}

impl std::error::Error for KeyError {}

pub(crate) struct BackupCipher {
    key: LessSafeKey,
    mac_key: hmac::Key,
    salt: [u8; SALT_BYTES],
    key_check: String,
}

impl std::fmt::Debug for BackupCipher {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("BackupCipher").finish_non_exhaustive()
    }
}

/// Checks a passphrase the operator configured.
pub(crate) fn validate_passphrase(passphrase: &str) -> Result<(), String> {
    if passphrase.chars().count() < MIN_KEY_CHARS {
        return Err(format!(
            "REPOMEMO_BACKUP_KEY must contain at least {MIN_KEY_CHARS} characters."
        ));
    }
    Ok(())
}

impl BackupCipher {
    fn derive(passphrase: &str, salt: [u8; SALT_BYTES], iterations: u32) -> Result<Self, KeyError> {
        validate_passphrase(passphrase).map_err(KeyError::Unusable)?;
        let iterations = NonZeroU32::new(iterations)
            .ok_or_else(|| KeyError::Unusable("The backup's key settings are invalid.".to_owned()))?;
        let mut material = [0u8; 32];
        pbkdf2::derive(
            pbkdf2::PBKDF2_HMAC_SHA256,
            iterations,
            &salt,
            passphrase.as_bytes(),
            &mut material,
        );
        let material_key = hmac::Key::new(hmac::HMAC_SHA256, &material);
        let check = hmac::sign(&material_key, CHECK_TEXT);
        let mac_key = hmac::Key::new(hmac::HMAC_SHA256, hmac::sign(&material_key, MANIFEST_LABEL).as_ref());
        let key = UnboundKey::new(&AES_256_GCM, &material)
            .map_err(|_| KeyError::Unusable("The backup key could not be set up.".to_owned()))?;
        Ok(Self {
            key: LessSafeKey::new(key),
            mac_key,
            salt,
            key_check: hex::encode(check.as_ref()),
        })
    }

    /// A cipher with a new random salt.
    pub(crate) fn create(passphrase: &str) -> Result<Self, KeyError> {
        let mut salt = [0u8; SALT_BYTES];
        SystemRandom::new()
            .fill(&mut salt)
            .map_err(|_| KeyError::Unusable("The system could not provide random bytes.".to_owned()))?;
        Self::derive(passphrase, salt, ITERATIONS)
    }

    /// The cipher a backup was made with, or [`KeyError::Mismatch`] when the
    /// passphrase is not the one it was made with.
    pub(crate) fn open(passphrase: &str, description: &BackupEncryption) -> Result<Self, KeyError> {
        if description.cipher != "aes-256-gcm" || description.kdf != "pbkdf2-hmac-sha256" {
            return Err(KeyError::Unusable(
                "This backup was sealed in a way this server does not know.".to_owned(),
            ));
        }
        if !KNOWN_ITERATIONS.contains(&description.iterations) {
            return Err(KeyError::Unusable(
                "This backup names a key setting this server does not know, so it was not opened.".to_owned(),
            ));
        }
        if description.chunk_bytes as usize != CHUNK_BYTES {
            return Err(KeyError::Unusable(
                "This backup uses a chunk size this server does not know.".to_owned(),
            ));
        }
        let salt: [u8; SALT_BYTES] = hex::decode(&description.salt)
            .ok()
            .and_then(|bytes| bytes.try_into().ok())
            .ok_or_else(|| KeyError::Unusable("The backup's key settings are invalid.".to_owned()))?;
        let cipher = Self::derive(passphrase, salt, description.iterations)?;
        if cipher.key_check != description.key_check {
            return Err(KeyError::Mismatch);
        }
        Ok(cipher)
    }

    pub(crate) fn description(&self) -> BackupEncryption {
        BackupEncryption {
            cipher: "aes-256-gcm".to_owned(),
            kdf: "pbkdf2-hmac-sha256".to_owned(),
            iterations: ITERATIONS,
            salt: hex::encode(self.salt),
            key_check: self.key_check.clone(),
            chunk_bytes: CHUNK_BYTES as u32,
            format: FORMAT_VERSION,
            files_digest: None,
            manifest_mac: None,
        }
    }

    /// The MAC (hex) of `text`, the manifest's fields, under a key derived from the backup key.
    pub(crate) fn manifest_mac(&self, text: &[u8]) -> String {
        hex::encode(hmac::sign(&self.mac_key, text).as_ref())
    }

    /// Whether `mac` (hex) is the MAC of `text`.
    pub(crate) fn manifest_mac_matches(&self, text: &[u8], mac: &str) -> bool {
        hex::decode(mac).is_ok_and(|mac| hmac::verify(&self.mac_key, text, &mac).is_ok())
    }

    /// The size a file of `plain` bytes has once sealed.
    pub(crate) fn sealed_len(plain: u64) -> u64 {
        let chunks = plain.div_ceil(CHUNK_BYTES as u64).max(1);
        HEADER_BYTES as u64 + plain + chunks * TAG_BYTES as u64
    }

    /// Seals `from` into `to`; returns the size of the plain file. `context` is where the file belongs (see [`place`]).
    pub(crate) fn seal_file(&self, from: &Path, to: &Path, context: &[u8]) -> Result<u64> {
        let result = self.seal_file_inner(from, to, context);
        if result.is_err() {
            let _ = std::fs::remove_file(to);
        }
        result
    }

    fn seal_file_inner(&self, from: &Path, to: &Path, context: &[u8]) -> Result<u64> {
        let mut input = File::open(from).with_context(|| format!("{} could not be read", from.display()))?;
        let mut output =
            BufWriter::new(File::create(to).with_context(|| format!("{} could not be written", to.display()))?);
        let (header, prefix) = new_header()?;
        output.write_all(&header)?;

        let mut plain_bytes = 0_u64;
        let mut counter = 0_u32;
        let mut current = read_up_to(&mut input, CHUNK_BYTES)?;
        loop {
            let next = read_up_to(&mut input, CHUNK_BYTES)?;
            let last = next.is_empty();
            plain_bytes += current.len() as u64;
            let mut chunk = current;
            self.key
                .seal_in_place_append_tag(
                    chunk_nonce(&prefix, counter),
                    chunk_aad(&header, last, context),
                    &mut chunk,
                )
                .map_err(|_| anyhow!("a chunk could not be sealed"))?;
            output.write_all(&chunk)?;
            if last {
                break;
            }
            current = next;
            counter = counter.checked_add(1).context("the file is too large to seal")?;
        }
        output.flush()?;
        Ok(plain_bytes)
    }

    /// A file as format 1 wrote it (before V0.11.241): the same chunks, with no place in the additional data.
    #[cfg(test)]
    pub(crate) fn seal_legacy_bytes(&self, plain: &[u8]) -> Vec<u8> {
        let mut header = [0u8; HEADER_BYTES];
        header[..MAGIC.len()].copy_from_slice(MAGIC);
        header[MAGIC.len()] = LEGACY_FORMAT_VERSION;
        let prefix = [3u8; PREFIX_BYTES];
        header[MAGIC.len() + 1..].copy_from_slice(&prefix);
        let mut out = header.to_vec();
        let chunks: Vec<&[u8]> = if plain.is_empty() {
            vec![&[]]
        } else {
            plain.chunks(CHUNK_BYTES).collect()
        };
        for (counter, chunk) in chunks.iter().enumerate() {
            let last = counter + 1 == chunks.len();
            let mut buffer = chunk.to_vec();
            self.key
                .seal_in_place_append_tag(
                    chunk_nonce(&prefix, counter as u32),
                    chunk_aad(&header, last, b""),
                    &mut buffer,
                )
                .unwrap();
            out.extend_from_slice(&buffer);
        }
        out
    }

    /// Opens `from` into `to`. A wrong key, a changed byte, a missing end and
    /// a chunk out of place all fail.
    pub(crate) fn open_file(&self, from: &Path, to: &Path, context: &[u8]) -> Result<()> {
        let result = self.open_file_inner(from, to, context);
        if result.is_err() {
            let _ = std::fs::remove_file(to);
        }
        result
    }

    fn open_file_inner(&self, from: &Path, to: &Path, context: &[u8]) -> Result<()> {
        let mut output =
            BufWriter::new(File::create(to).with_context(|| format!("{} could not be written", to.display()))?);
        self.read_chunks(from, context, |plain, _, _| Ok(output.write_all(plain)?))?;
        output.flush()?;
        Ok(())
    }

    /// Opens `from`, which this cipher sealed, and seals it again with `new` into `to`, a chunk at a time, so
    /// the plain text is never whole in memory and never on the disk (V0.3.24). The new file has a header of its
    /// own; a wrong key, a changed byte or a missing end fails as it does when opening.
    pub(crate) fn reseal_file(&self, new: &BackupCipher, from: &Path, to: &Path, context: &[u8]) -> Result<()> {
        let result = self.reseal_file_inner(new, from, to, context);
        if result.is_err() {
            let _ = std::fs::remove_file(to);
        }
        result
    }

    fn reseal_file_inner(&self, new: &BackupCipher, from: &Path, to: &Path, context: &[u8]) -> Result<()> {
        let mut output =
            BufWriter::new(File::create(to).with_context(|| format!("{} could not be written", to.display()))?);
        let (header, prefix) = new_header()?;
        output.write_all(&header)?;
        self.read_chunks(from, context, |plain, counter, last| {
            let mut chunk = plain.to_vec();
            new.key
                .seal_in_place_append_tag(
                    chunk_nonce(&prefix, counter),
                    chunk_aad(&header, last, context),
                    &mut chunk,
                )
                .map_err(|_| anyhow!("a chunk could not be sealed"))?;
            Ok(output.write_all(&chunk)?)
        })?;
        output.flush()?;
        Ok(())
    }

    /// Opens the sealed file `from` a chunk at a time and hands each plain chunk, its number and whether it is the
    /// last to `each`. A wrong key, a changed byte, a missing end and a chunk out of place all fail.
    fn read_chunks(
        &self,
        from: &Path,
        context: &[u8],
        mut each: impl FnMut(&[u8], u32, bool) -> Result<()>,
    ) -> Result<()> {
        let name = from
            .file_name()
            .map(|name| name.to_string_lossy().into_owned())
            .unwrap_or_default();
        let mut input = File::open(from).with_context(|| format!("{name} could not be read"))?;
        let mut header = [0u8; HEADER_BYTES];
        input
            .read_exact(&mut header)
            .with_context(|| format!("{name} is too short to be a sealed file"))?;
        if &header[..MAGIC.len()] != MAGIC || !matches!(header[MAGIC.len()], FORMAT_VERSION | LEGACY_FORMAT_VERSION) {
            bail!("{name} is not a sealed backup file this server can read");
        }
        let prefix: [u8; PREFIX_BYTES] = header[MAGIC.len() + 1..].try_into().expect("fixed length");

        let mut counter = 0_u32;
        let mut current = read_up_to(&mut input, CHUNK_BYTES + TAG_BYTES)?;
        loop {
            if current.len() < TAG_BYTES {
                bail!("{name} ends before its end marker, so it is incomplete");
            }
            let next = read_up_to(&mut input, CHUNK_BYTES + TAG_BYTES)?;
            let last = next.is_empty();
            let plain = self
                .key
                .open_in_place(
                    chunk_nonce(&prefix, counter),
                    chunk_aad(&header, last, context),
                    &mut current,
                )
                .map_err(|_| {
                    anyhow!("{name} does not open: it was changed, is incomplete or was sealed with another key")
                })?;
            each(plain, counter, last)?;
            if last {
                break;
            }
            current = next;
            counter = counter.checked_add(1).context("the file is too large to open")?;
        }
        Ok(())
    }
}

/// A fresh header for a sealed file: the format and a random prefix for the chunks' nonces.
fn new_header() -> Result<([u8; HEADER_BYTES], [u8; PREFIX_BYTES])> {
    let mut header = [0u8; HEADER_BYTES];
    header[..MAGIC.len()].copy_from_slice(MAGIC);
    header[MAGIC.len()] = FORMAT_VERSION;
    let mut prefix = [0u8; PREFIX_BYTES];
    SystemRandom::new()
        .fill(&mut prefix)
        .map_err(|_| anyhow!("the system could not provide random bytes"))?;
    header[MAGIC.len() + 1..].copy_from_slice(&prefix);
    Ok((header, prefix))
}

fn chunk_nonce(prefix: &[u8; PREFIX_BYTES], counter: u32) -> Nonce {
    let mut bytes = [0u8; NONCE_LEN];
    bytes[..PREFIX_BYTES].copy_from_slice(prefix);
    bytes[PREFIX_BYTES..].copy_from_slice(&counter.to_be_bytes());
    Nonce::assume_unique_for_key(bytes)
}

/// The header, whether this is the file's last chunk and, from format 2, the place the file belongs to. A format 1 file
/// was sealed without a place, so none is added when one is opened (the legacy reader).
fn chunk_aad(header: &[u8; HEADER_BYTES], last: bool, context: &[u8]) -> Aad<Vec<u8>> {
    let mut bytes = Vec::with_capacity(HEADER_BYTES + 1 + context.len());
    bytes.extend_from_slice(header);
    bytes.push(u8::from(last));
    if header[MAGIC.len()] != LEGACY_FORMAT_VERSION {
        bytes.extend_from_slice(context);
    }
    Aad::from(bytes)
}

/// The place a sealed file belongs to: the backup's name and the file's path in the backup (forward slashes, with the
/// `.enc` suffix). It goes into every chunk's additional data, so the file opens only there.
pub(crate) fn place(backup: &str, relative: &str) -> Vec<u8> {
    format!("repomemo backup file\n{backup}\n{}", relative.replace('\\', "/")).into_bytes()
}

/// Up to `limit` bytes, fewer only at the end of the input.
fn read_up_to(input: &mut impl Read, limit: usize) -> std::io::Result<Vec<u8>> {
    let mut buffer = vec![0u8; limit];
    let mut filled = 0;
    while filled < limit {
        let read = input.read(&mut buffer[filled..])?;
        if read == 0 {
            break;
        }
        filled += read;
    }
    buffer.truncate(filled);
    Ok(buffer)
}

#[cfg(test)]
mod tests {
    use super::*;

    const PASSPHRASE: &str = "a long enough passphrase for tests";
    /// Where the files of these tests belong.
    const CTX: &[u8] = b"repomemo backup file\nbackup-20261001-000000\nrepomemo.sqlite.enc";

    fn folder(label: &str) -> std::path::PathBuf {
        let path = std::env::temp_dir().join(format!(
            "repomemo-backup-crypto-{label}-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map(|elapsed| elapsed.as_nanos())
                .unwrap_or_default()
        ));
        std::fs::create_dir_all(&path).unwrap();
        path
    }

    fn cipher() -> BackupCipher {
        BackupCipher::create(PASSPHRASE).unwrap()
    }

    #[test]
    fn files_of_every_size_round_trip_and_have_the_size_that_is_predicted() {
        let dir = folder("sizes");
        let cipher = cipher();
        for size in [
            0usize,
            1,
            100,
            CHUNK_BYTES - 1,
            CHUNK_BYTES,
            CHUNK_BYTES + 1,
            CHUNK_BYTES * 3,
            CHUNK_BYTES * 3 + 17,
        ] {
            let plain: Vec<u8> = (0..size).map(|index| (index % 251) as u8).collect();
            let (source, sealed, opened) = (dir.join("plain"), dir.join("sealed"), dir.join("opened"));
            std::fs::write(&source, &plain).unwrap();
            assert_eq!(cipher.seal_file(&source, &sealed, CTX).unwrap(), size as u64);
            assert_eq!(
                std::fs::metadata(&sealed).unwrap().len(),
                BackupCipher::sealed_len(size as u64),
                "size {size}"
            );
            cipher.open_file(&sealed, &opened, CTX).unwrap();
            assert_eq!(std::fs::read(&opened).unwrap(), plain, "size {size}");
        }
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn a_sealed_file_shows_nothing_of_its_content() {
        let dir = folder("opaque");
        let cipher = cipher();
        let (source, sealed) = (dir.join("plain"), dir.join("sealed"));
        std::fs::write(&source, b"The refund policy is confidential and must not appear.").unwrap();
        cipher.seal_file(&source, &sealed, CTX).unwrap();
        let bytes = std::fs::read(&sealed).unwrap();
        assert!(!bytes.windows(6).any(|window| window == b"refund"));
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn a_changed_byte_a_cut_end_and_a_wrong_key_all_fail_and_leave_nothing() {
        let dir = folder("tamper");
        let cipher = cipher();
        let (source, sealed, opened) = (dir.join("plain"), dir.join("sealed"), dir.join("opened"));
        std::fs::write(&source, vec![7u8; CHUNK_BYTES * 2 + 5]).unwrap();
        cipher.seal_file(&source, &sealed, CTX).unwrap();
        let good = std::fs::read(&sealed).unwrap();

        let mut changed = good.clone();
        changed[HEADER_BYTES + 10] ^= 1;
        std::fs::write(&sealed, &changed).unwrap();
        assert!(cipher.open_file(&sealed, &opened, CTX).is_err());
        assert!(!opened.exists(), "a failed opening leaves no partial file");

        // The end dropped: the last whole chunk is no longer marked last.
        let cut = HEADER_BYTES + 2 * (CHUNK_BYTES + TAG_BYTES);
        std::fs::write(&sealed, &good[..cut]).unwrap();
        assert!(cipher.open_file(&sealed, &opened, CTX).is_err());
        std::fs::write(&sealed, &good[..good.len() - 3]).unwrap();
        assert!(cipher.open_file(&sealed, &opened, CTX).is_err());

        // Two chunks swapped.
        let mut swapped = good.clone();
        let (first, second) = (HEADER_BYTES, HEADER_BYTES + CHUNK_BYTES + TAG_BYTES);
        let chunk = CHUNK_BYTES + TAG_BYTES;
        let (a, b) = (
            good[first..first + chunk].to_vec(),
            good[second..second + chunk].to_vec(),
        );
        swapped[first..first + chunk].copy_from_slice(&b);
        swapped[second..second + chunk].copy_from_slice(&a);
        std::fs::write(&sealed, &swapped).unwrap();
        assert!(cipher.open_file(&sealed, &opened, CTX).is_err());

        // Another key, even with the right salt.
        std::fs::write(&sealed, &good).unwrap();
        let other = BackupCipher::derive("another passphrase, also long", cipher.salt, ITERATIONS).unwrap();
        assert!(other.open_file(&sealed, &opened, CTX).is_err());
        cipher.open_file(&sealed, &opened, CTX).unwrap();
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn the_manifest_description_recognises_only_the_right_passphrase() {
        let cipher = cipher();
        let description = cipher.description();
        assert!(description.salt.len() == SALT_BYTES * 2 && description.key_check.len() == 64);
        assert!(!serde_json::to_string(&description).unwrap().contains(PASSPHRASE));
        assert!(BackupCipher::open(PASSPHRASE, &description).is_ok());
        assert!(matches!(
            BackupCipher::open("a different passphrase of length", &description),
            Err(KeyError::Mismatch)
        ));
        assert!(matches!(
            BackupCipher::open("short", &description),
            Err(KeyError::Unusable(_))
        ));
        let mut odd = description.clone();
        odd.cipher = "rot13".to_owned();
        assert!(matches!(
            BackupCipher::open(PASSPHRASE, &odd),
            Err(KeyError::Unusable(_))
        ));
        // The same salt and passphrase make the same key.
        let again = BackupCipher::open(PASSPHRASE, &description).unwrap();
        assert_eq!(again.description(), description);
    }

    #[test]
    fn passphrases_must_be_long_enough() {
        assert!(validate_passphrase("short").is_err());
        assert!(validate_passphrase(PASSPHRASE).is_ok());
    }

    #[test]
    fn a_file_sealed_again_opens_with_the_new_key_only_and_holds_the_same_bytes() {
        let dir = folder("reseal");
        let (old, new) = (
            cipher(),
            BackupCipher::create("a second long enough passphrase").unwrap(),
        );
        for size in [0usize, 1, CHUNK_BYTES, CHUNK_BYTES + 1, CHUNK_BYTES * 3 + 17] {
            let plain: Vec<u8> = (0..size).map(|index| (index % 241) as u8).collect();
            let (source, sealed, again, opened) = (
                dir.join("plain"),
                dir.join("sealed"),
                dir.join("again"),
                dir.join("opened"),
            );
            std::fs::write(&source, &plain).unwrap();
            old.seal_file(&source, &sealed, CTX).unwrap();
            old.reseal_file(&new, &sealed, &again, CTX).unwrap();
            assert_eq!(
                std::fs::metadata(&again).unwrap().len(),
                BackupCipher::sealed_len(size as u64),
                "size {size}"
            );
            assert_ne!(
                std::fs::read(&sealed).unwrap(),
                std::fs::read(&again).unwrap(),
                "size {size}"
            );
            assert!(
                old.open_file(&again, &opened, CTX).is_err(),
                "the old key no longer opens it"
            );
            assert!(!opened.exists());
            new.open_file(&again, &opened, CTX).unwrap();
            assert_eq!(std::fs::read(&opened).unwrap(), plain, "size {size}");
        }

        // Sealing again fails like opening: a wrong key, a changed byte, a cut end; and leaves nothing.
        let (source, sealed, again) = (dir.join("plain"), dir.join("sealed"), dir.join("again"));
        std::fs::write(&source, vec![9u8; CHUNK_BYTES * 2]).unwrap();
        old.seal_file(&source, &sealed, CTX).unwrap();
        assert!(
            new.reseal_file(&old, &sealed, &again, CTX).is_err(),
            "sealed by another key"
        );
        assert!(!again.exists());
        let mut bytes = std::fs::read(&sealed).unwrap();
        let last = bytes.len() - 20;
        bytes[last] ^= 1;
        std::fs::write(&sealed, &bytes).unwrap();
        assert!(old.reseal_file(&new, &sealed, &again, CTX).is_err(), "a changed byte");
        assert!(!again.exists());
        bytes.truncate(HEADER_BYTES + CHUNK_BYTES + TAG_BYTES);
        std::fs::write(&sealed, &bytes).unwrap();
        assert!(old.reseal_file(&new, &sealed, &again, CTX).is_err(), "a cut end");
        assert!(!again.exists());
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn a_file_opens_only_in_the_place_it_was_sealed_for() {
        let dir = folder("place");
        let cipher = cipher();
        let (source, sealed, opened) = (dir.join("plain"), dir.join("sealed"), dir.join("opened"));
        std::fs::write(&source, b"the accounts of one backup").unwrap();
        cipher.seal_file(&source, &sealed, CTX).unwrap();
        cipher.open_file(&sealed, &opened, CTX).unwrap();
        for (label, other) in [
            ("another backup", place("backup-20261002-000000", "repomemo.sqlite.enc")),
            ("another path", place("backup-20261001-000000", "blobs/ab/x.enc")),
            ("no place", Vec::new()),
        ] {
            assert!(cipher.open_file(&sealed, &opened, &other).is_err(), "{label}");
            assert!(!opened.exists(), "{label}: nothing is left behind");
        }
        assert_eq!(
            place("backup-1", "blobs\\ab\\x.enc"),
            place("backup-1", "blobs/ab/x.enc"),
            "paths are written with forward slashes"
        );
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn a_format_1_file_still_opens_and_sealing_it_again_writes_format_2() {
        let dir = folder("legacy");
        let (old, new) = (
            cipher(),
            BackupCipher::create("a second long enough passphrase").unwrap(),
        );
        for size in [0usize, 5, CHUNK_BYTES, CHUNK_BYTES * 2 + 9] {
            let plain: Vec<u8> = (0..size).map(|index| (index % 239) as u8).collect();
            let (legacy, opened, again, reopened) = (
                dir.join("legacy"),
                dir.join("opened"),
                dir.join("again"),
                dir.join("reopened"),
            );
            std::fs::write(&legacy, old.seal_legacy_bytes(&plain)).unwrap();
            old.open_file(&legacy, &opened, CTX).unwrap();
            assert_eq!(std::fs::read(&opened).unwrap(), plain, "size {size}");
            old.reseal_file(&new, &legacy, &again, CTX).unwrap();
            assert_eq!(std::fs::read(&again).unwrap()[MAGIC.len()], FORMAT_VERSION);
            new.open_file(&again, &reopened, CTX).unwrap();
            assert_eq!(std::fs::read(&reopened).unwrap(), plain, "size {size}");
            assert!(
                new.open_file(&again, &reopened, b"elsewhere").is_err(),
                "now bound to its place"
            );
        }
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn the_manifest_mac_follows_the_key_and_the_text_and_unknown_iteration_counts_are_refused() {
        let (one, other) = (cipher(), BackupCipher::create("another passphrase, also long").unwrap());
        let mac = one.manifest_mac(b"name=backup-1");
        assert!(one.manifest_mac_matches(b"name=backup-1", &mac));
        assert!(!one.manifest_mac_matches(b"name=backup-2", &mac), "another text");
        assert!(!other.manifest_mac_matches(b"name=backup-1", &mac), "another key");
        assert!(!one.manifest_mac_matches(b"name=backup-1", "not hex"));
        assert_eq!(one.description().format, FORMAT_VERSION);

        let mut description = one.description();
        description.iterations = 2_000_000_000;
        assert!(matches!(
            BackupCipher::open(PASSPHRASE, &description),
            Err(KeyError::Unusable(_))
        ));
        let old_manifest: BackupEncryption = serde_json::from_str(
            r#"{"cipher":"aes-256-gcm","kdf":"pbkdf2-hmac-sha256","iterations":600000,"salt":"00","key_check":"00","chunk_bytes":65536}"#,
        )
        .unwrap();
        assert_eq!(
            old_manifest.format, LEGACY_FORMAT_VERSION,
            "a manifest without a format is format 1"
        );
    }
}
