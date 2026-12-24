//! What the server does before it brings an existing database up to date (V0.12.130). Everything here happens before the first
//! change, so a refusal leaves the database at the version it had.

use anyhow::{bail, Context, Result};
use repomemo_storage::{StorageConfig, StorageEngine};

use crate::backup::DATABASE_FILE;

/// Room left on the disk besides what the update needs.
const SPARE_BYTES: u64 = 64 * 1024 * 1024;

/// Looks at the database `config` names and, when this release has to update it, makes sure that it can and backs it up:
/// sealed when there is a backup key, and not at all with `REPOMEMO_UPGRADE_BACKUP=false`.
pub(crate) async fn prepare(config: StorageConfig, backup: bool, key: Option<&str>) -> Result<()> {
    let Some(storage) = StorageEngine::open_before_upgrade(config).await? else {
        return Ok(());
    };
    let result = make_ready(&storage, backup, key).await;
    storage.close().await;
    result.context("The database was not updated, and nothing was changed")
}

async fn make_ready(storage: &StorageEngine, backup: bool, key: Option<&str>) -> Result<()> {
    if backup {
        let from = storage.last_version();
        tracing::info!(from, "Backing up before the database is updated");
        let name = crate::backup::before_upgrade(storage, key.map(Into::into), &from)
            .await
            .context("it could not be backed up first (REPOMEMO_UPGRADE_BACKUP=false updates it without a backup)")?;
        tracing::info!(target: "audit", backup = %name, "Backed up before the database is updated");
    }
    // Last, because the backup may be on the same disk.
    check_disk(storage)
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

    #[tokio::test]
    async fn an_older_database_is_backed_up_and_a_new_one_is_not() {
        let dir = std::env::temp_dir().join(format!("repomemo-before-upgrade-{}", uuid::Uuid::new_v4()));
        let config = || repomemo_storage::StorageConfig::new(dir.clone());
        super::prepare(config(), true, None).await.unwrap();
        assert!(!dir.exists(), "nothing is made for a new environment");
        let storage = repomemo_storage::StorageEngine::open(config()).await.unwrap();
        super::prepare(config(), true, None).await.unwrap();
        assert!(!dir.join("backups").exists(), "it is up to date");

        std::fs::write(dir.join("repomemo.version"), "0.12.1\n").unwrap();
        super::make_ready(&storage, false, None).await.unwrap();
        assert!(!dir.join("backups").exists(), "told not to");
        super::make_ready(&storage, true, None).await.unwrap();
        let names: Vec<_> = std::fs::read_dir(dir.join("backups"))
            .unwrap()
            .map(|entry| entry.unwrap().file_name().into_string().unwrap())
            .collect();
        assert!(names.len() == 1 && names[0].contains("-0_12_1-to-0_"), "{names:?}");
        storage.close().await;
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn an_update_needs_room_for_the_whole_database_again() {
        assert!(enough_room(SPARE_BYTES + 100, 100).is_ok());
        let error = enough_room(SPARE_BYTES + 99, 100).unwrap_err().to_string();
        assert!(error.contains("65 MiB free") && error.contains("make room"), "{error}");
    }
}
