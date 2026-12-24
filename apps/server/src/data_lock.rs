//! One server for a data folder (V0.12.187): two would each hold a queue, a cache and a key file of their own over the same files.

use std::{
    fs::{File, TryLockError},
    path::Path,
};

use anyhow::{bail, Context, Result};
pub(crate) use repomemo_storage::LOCK_FILE;

/// Takes the folder until the file that is returned is dropped. The operating system holds the lock, so one left by a server that
/// was killed is gone with it. `None` on a file system that has no locks.
pub(crate) fn take(dir: &Path) -> Result<Option<File>> {
    std::fs::create_dir_all(dir).with_context(|| format!("{} could not be created", dir.display()))?;
    let path = dir.join(LOCK_FILE);
    let file = File::options()
        .create(true)
        .truncate(false)
        .write(true)
        .open(&path)
        .with_context(|| format!("{} could not be opened", path.display()))?;
    match file.try_lock() {
        Ok(()) => Ok(Some(file)),
        Err(TryLockError::WouldBlock) => bail!(
            "another RepoMemo server is using {}. Stop it first, or give this one a folder of its own",
            dir.display()
        ),
        Err(TryLockError::Error(error)) => {
            tracing::warn!(folder = %dir.display(), %error, "The data folder cannot be locked: make sure only one server uses it");
            Ok(None)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_folder_has_one_server_and_is_free_when_it_ends() {
        let dir = std::env::temp_dir().join(format!("repomemo-lock-{}", uuid::Uuid::new_v4()));
        let held = take(&dir).unwrap();
        assert!(held.is_some());
        let refused = take(&dir).unwrap_err().to_string();
        assert!(refused.contains("another RepoMemo server"), "{refused}");
        drop(held);
        // The file stays; what counts is who holds it.
        assert!(dir.join(LOCK_FILE).is_file());
        assert!(take(&dir).unwrap().is_some());
        std::fs::remove_dir_all(dir).unwrap();
    }
}
