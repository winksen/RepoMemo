//! What the server does before it brings an existing database up to date (V0.12.130). Everything here happens before the first
//! change, so a refusal leaves the database at the version it had.

use anyhow::{bail, Context, Result};
use repomemo_storage::{StorageConfig, StorageEngine};

use crate::backup::DATABASE_FILE;

/// Room left on the disk besides what the update needs.
const SPARE_BYTES: u64 = 64 * 1024 * 1024;

/// Looks at the database `config` names and, when this release has to update it, makes sure that it can.
pub(crate) async fn prepare(config: StorageConfig) -> Result<()> {
    let Some(storage) = StorageEngine::open_before_upgrade(config).await? else {
        return Ok(());
    };
    let result = check_disk(&storage).context("The database was not updated, and nothing was changed");
    storage.close().await;
    result
}

/// An update may write every page of the database again, into the write-ahead log beside it. A PostgreSQL server has a disk of
/// its own, which cannot be seen from here.
fn check_disk(storage: &StorageEngine) -> Result<()> {
    if storage.on_postgres() {
        return Ok(());
    }
    let database = std::fs::metadata(storage.db_dir().join(DATABASE_FILE))?.len();
    match crate::quotas::free_disk_bytes(storage.db_dir()) {
        Some(free) => enough_room(free, database),
        None => Ok(()),
    }
}

fn enough_room(free: u64, database: u64) -> Result<()> {
    let needed = database + SPARE_BYTES;
    if free < needed {
        let mib = |bytes: u64| bytes.div_ceil(1024 * 1024);
        bail!(
            "updating it needs {} MiB free on its disk, and {} MiB are; make room and start again",
            mib(needed),
            mib(free)
        );
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::{enough_room, SPARE_BYTES};

    #[test]
    fn an_update_needs_room_for_the_whole_database_again() {
        assert!(enough_room(SPARE_BYTES + 100, 100).is_ok());
        let error = enough_room(SPARE_BYTES + 99, 100).unwrap_err().to_string();
        assert!(error.contains("65 MiB free") && error.contains("make room"), "{error}");
    }
}
