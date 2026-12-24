//! A database written by a newer RepoMemo is refused, not opened (V0.4.36). An older program that opened it would run against
//! tables it does not know, and could damage them. Two signs are read before anything is changed: a marker file beside the
//! database that every start leaves (the release that last wrote it), and the migrations the database has applied.

use std::path::Path;

use anyhow::{bail, Result};
use sqlx::SqlitePool;

use super::{MIGRATOR, POSTGRES_MIGRATOR};

/// The file beside the database that names the release that last opened it.
pub(crate) const MARKER_FILE: &str = "repomemo.version";

/// This program's release.
pub(crate) const THIS_VERSION: &str = env!("CARGO_PKG_VERSION");

fn parse(version: &str) -> Option<(u64, u64, u64)> {
    let mut parts = version.trim().split(['.', '-', '+']);
    Some((
        parts.next()?.parse().ok()?,
        parts.next()?.parse().ok()?,
        parts.next()?.parse().ok()?,
    ))
}

/// Refuses when the marker names a release newer than `current`, or the database has a migration beyond `known`.
/// Changes nothing.
pub(crate) fn check(marker: Option<&str>, applied: Option<i64>, known: Option<i64>, current: &str) -> Result<()> {
    if let (Some(written), Some(now)) = (
        marker.and_then(|text| parse(text).map(|parsed| (text.trim(), parsed))),
        parse(current),
    ) {
        if written.1 > now {
            bail!(
                "this database was written by RepoMemo {}, which is newer than this program ({current}). Nothing was changed. Start {} or later, or restore a backup made before the upgrade (the upgrade guide, docs/DIRECT_UPGRADE.md).",
                written.0,
                written.0
            );
        }
    }
    if let (Some(applied), Some(known)) = (applied, known) {
        if applied > known {
            bail!(
                "this database has migration {applied}, which this program ({current}, which knows up to {known}) does not; it was written by a newer RepoMemo. Nothing was changed. Start the newer release, or restore a backup made before the upgrade."
            );
        }
    }
    Ok(())
}

/// Refuses a PostgreSQL database with a migration this program does not know. The marker says nothing here: it is this server's,
/// and the address may name another database.
pub(crate) async fn refuse_newer_postgres(pool: &sqlx::PgPool) -> Result<()> {
    check(
        None,
        applied_on_postgres(pool).await?,
        POSTGRES_MIGRATOR.iter().map(|migration| migration.version).max(),
        THIS_VERSION,
    )
}

/// The newest backup in `backups` that an upgrade made of data this program can open, for the message that refuses a newer
/// database.
pub(crate) fn backup_to_restore(backups: &Path, current: &str) -> Option<String> {
    let current = parse(current)?;
    std::fs::read_dir(backups)
        .ok()?
        .flatten()
        .filter_map(|entry| entry.file_name().into_string().ok())
        .filter(|name| {
            // backup-<date>-<time>-<from>-to-<to>
            let from = name.splitn(4, '-').nth(3).and_then(|rest| rest.split_once("-to-"));
            from.and_then(|(from, _)| parse(&from.replace('_', ".")))
                .is_some_and(|from| from <= current)
        })
        .max()
}

/// Adds the backup to restore to a refusal, when there is one.
pub(crate) fn with_backup(error: anyhow::Error, backups: &Path) -> anyhow::Error {
    match backup_to_restore(backups, THIS_VERSION) {
        Some(name) if error.to_string().contains("Nothing was changed") => anyhow::anyhow!(
            "{error} The backup made before that upgrade is {}.",
            backups.join(name).display()
        ),
        _ => error,
    }
}

/// The newest migration a PostgreSQL database has applied; `None` for a new one.
pub(crate) async fn applied_on_postgres(pool: &sqlx::PgPool) -> Result<Option<i64>> {
    let has_table: bool = sqlx::query_scalar("SELECT to_regclass('_sqlx_migrations') IS NOT NULL")
        .fetch_one(pool)
        .await?;
    if !has_table {
        return Ok(None);
    }
    Ok(sqlx::query_scalar("SELECT MAX(version) FROM _sqlx_migrations")
        .fetch_one(pool)
        .await?)
}

/// Reads the two signs and refuses if they say the database is from the future. Answers the newest migration it has.
pub(crate) async fn refuse_newer_database(pool: &SqlitePool, db_dir: &Path) -> Result<Option<i64>> {
    let marker = std::fs::read_to_string(db_dir.join(MARKER_FILE)).ok();
    let has_table: Option<i64> =
        sqlx::query_scalar("SELECT 1 FROM sqlite_master WHERE type = 'table' AND name = '_sqlx_migrations'")
            .fetch_optional(pool)
            .await?;
    let applied: Option<i64> = if has_table.is_some() {
        sqlx::query_scalar("SELECT MAX(version) FROM _sqlx_migrations")
            .fetch_one(pool)
            .await?
    } else {
        None
    };
    check(
        marker.as_deref(),
        applied,
        MIGRATOR.iter().map(|migration| migration.version).max(),
        THIS_VERSION,
    )?;
    Ok(applied)
}

/// The release that last opened the database beside `db_dir`; `unknown` for one before V0.4.36.
pub(crate) fn last_version(db_dir: &Path) -> String {
    std::fs::read_to_string(db_dir.join(MARKER_FILE))
        .ok()
        .filter(|text| parse(text).is_some())
        .map_or_else(|| "unknown".to_owned(), |text| text.trim().to_owned())
}

/// How the name of the backup made before an upgrade ends: both versions, with nothing a folder name may not have.
pub fn upgrade_backup_suffix(from: &str) -> String {
    format!("-{from}-to-{THIS_VERSION}").replace(['.', '+'], "_")
}

/// Leaves the marker: this release has opened the database. It never goes backwards.
pub(crate) fn leave_marker(db_dir: &Path) {
    let current = parse(THIS_VERSION);
    let written = std::fs::read_to_string(db_dir.join(MARKER_FILE))
        .ok()
        .and_then(|text| parse(&text));
    if written.is_none_or(|written| Some(written) < current) {
        let _ = std::fs::write(db_dir.join(MARKER_FILE), format!("{THIS_VERSION}\n"));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_newer_marker_is_refused_naming_both_versions() {
        let error = check(Some("0.5.1\n"), None, None, "0.4.36").unwrap_err().to_string();
        assert!(
            error.contains("RepoMemo 0.5.1") && error.contains("(0.4.36)") && error.contains("Nothing was changed"),
            "{error}"
        );
        assert!(
            check(Some("0.4.37"), None, None, "0.4.36").is_err(),
            "a newer patch counts"
        );
    }

    #[test]
    fn the_same_or_an_older_marker_and_no_marker_are_fine() {
        for marker in [
            Some("0.4.36"),
            Some("0.4.35"),
            Some("0.3.27\n"),
            Some("not a version"),
            None,
        ] {
            assert!(check(marker, None, None, "0.4.36").is_ok(), "{marker:?}");
        }
    }

    #[test]
    fn a_migration_this_program_does_not_know_is_refused() {
        let error = check(None, Some(45), Some(43), "0.4.36").unwrap_err().to_string();
        assert!(
            error.contains("migration 45") && error.contains("knows up to 43") && error.contains("0.4.36"),
            "{error}"
        );
        assert!(check(None, Some(43), Some(43), "0.4.36").is_ok());
        assert!(check(None, None, Some(43), "0.4.36").is_ok(), "a new database has none");
    }

    #[test]
    fn the_newest_backup_this_program_can_open_is_named() {
        let dir = std::env::temp_dir().join(format!("repomemo-backups-{}", uuid::Uuid::new_v4()));
        assert_eq!(backup_to_restore(&dir, "0.12.5"), None);
        for name in [
            "backup-20261201-000000-0_12_1-to-0_12_4",
            "backup-20261202-000000-0_12_5-to-0_12_9",
            "backup-20261203-000000-0_12_9-to-0_13_0",
            "backup-20261204-000000",
            "backup-20261205-000000-unknown-to-0_13_0",
        ] {
            std::fs::create_dir_all(dir.join(name)).unwrap();
        }
        let named = backup_to_restore(&dir, "0.12.5");
        assert_eq!(named.as_deref(), Some("backup-20261202-000000-0_12_5-to-0_12_9"));
        let refused = check(Some("99.0.0"), None, None, THIS_VERSION).unwrap_err();
        assert!(with_backup(refused, &dir)
            .to_string()
            .contains("made before that upgrade is"));
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn the_marker_never_goes_backwards() {
        let dir = std::env::temp_dir().join(format!("repomemo-marker-{}", uuid::Uuid::new_v4()));
        std::fs::create_dir_all(&dir).unwrap();
        leave_marker(&dir);
        assert_eq!(
            std::fs::read_to_string(dir.join(MARKER_FILE)).unwrap().trim(),
            THIS_VERSION
        );
        std::fs::write(dir.join(MARKER_FILE), "99.0.0\n").unwrap();
        leave_marker(&dir);
        assert_eq!(std::fs::read_to_string(dir.join(MARKER_FILE)).unwrap().trim(), "99.0.0");
        std::fs::remove_dir_all(dir).unwrap();
    }
}
