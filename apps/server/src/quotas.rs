//! Limits that keep one person or workspace from filling the disk: storage
//! per workspace, uploads per hour, workspaces per person, and a floor of
//! free disk space (roadmap O4). All are run-time settings; 0 turns one off.

use std::path::Path;

use crate::*;

/// Free bytes on the disk that holds `path`, when the platform tells.
pub(crate) fn free_disk_bytes(path: &Path) -> Option<u64> {
    #[cfg(windows)]
    {
        use std::os::windows::ffi::OsStrExt;
        extern "system" {
            fn GetDiskFreeSpaceExW(
                directory: *const u16,
                available_to_caller: *mut u64,
                total: *mut u64,
                total_free: *mut u64,
            ) -> i32;
        }
        let wide = path.as_os_str().encode_wide().chain(Some(0)).collect::<Vec<u16>>();
        let (mut available, mut total, mut free) = (0_u64, 0_u64, 0_u64);
        // SAFETY: `wide` is a NUL-terminated UTF-16 path that outlives the
        // call, and the three pointers are to live, writable u64 values.
        let succeeded = unsafe { GetDiskFreeSpaceExW(wide.as_ptr(), &mut available, &mut total, &mut free) };
        (succeeded != 0).then_some(available)
    }
    #[cfg(unix)]
    {
        let output = std::process::Command::new("df")
            .arg("-Pk")
            .arg("--")
            .arg(path)
            .output()
            .ok()?;
        let text = String::from_utf8(output.stdout).ok()?;
        let kilobytes = text.lines().nth(1)?.split_whitespace().nth(3)?.parse::<u64>().ok()?;
        Some(kilobytes.saturating_mul(1024))
    }
    #[cfg(not(any(windows, unix)))]
    {
        let _ = path;
        None
    }
}

const MIB: u64 = 1024 * 1024;

/// Refuses new content when the disk is nearly full, the workspace is over
/// its storage allowance, or (for an upload) the person has uploaded too much
/// this hour. `incoming` is the size of what is about to be stored.
pub(crate) async fn check_incoming(
    state: &AppState,
    subject: &AuthenticatedSubject,
    workspace_id: &str,
    incoming: u64,
    is_upload: bool,
) -> Result<(), ApiError> {
    let settings = state.settings();
    if settings.disk_floor_mb > 0 {
        let free = free_disk_bytes(Path::new(&state.instance.data_dir));
        if free.is_some_and(|free| free < settings.disk_floor_mb * MIB + incoming) {
            tracing::warn!(target: "audit", free_bytes = ?free, "An upload was refused: the disk is nearly full");
            return Err(ApiError::new(
                StatusCode::INSUFFICIENT_STORAGE,
                "disk_low",
                "The server is nearly out of disk space, so nothing can be stored right now. Tell an administrator.",
            ));
        }
    }
    if settings.workspace_storage_mb > 0 {
        // The server's copies of remote repositories count like files do.
        let used = state
            .storage
            .workspace_stored_bytes(workspace_id)
            .await
            .map_err(map_storage_error)?
            .max(0) as u64
            + state
                .core
                .workspace_clone_bytes(workspace_id)
                .await
                .map_err(map_storage_error)?;
        let allowance = settings.workspace_storage_mb * MIB;
        if used + incoming > allowance {
            return Err(ApiError::new(
                StatusCode::PAYLOAD_TOO_LARGE,
                "workspace_full",
                format!(
                    "This workspace holds {} of its {} allowance. Delete evidence or ask an administrator for more room.",
                    format_bytes(used),
                    format_bytes(allowance)
                ),
            ));
        }
    }
    if is_upload {
        state
            .guards
            .uploads
            .check(&subject.user_id, settings.upload_quota)
            .map_err(|wait| {
                too_many_requests(
                    format!(
                        "You have reached the limit of {} uploads per hour on this server. Try again in {}.",
                        settings.upload_quota.limit,
                        wait_text(wait)
                    ),
                    wait,
                )
            })?;
    }
    Ok(())
}

/// Whether a repository sync may start: the disk has its floor of free space
/// and the workspace is under its storage allowance. The size of what a sync
/// will add is not known in advance, so a sync can go past the allowance by
/// one repository; the next one is refused (review third pass, R2-1).
pub(crate) async fn room_for_sync(
    core: &repomemo_api::RepoMemoCore,
    settings: &RuntimeSettings,
    workspace_id: &str,
) -> Result<(), String> {
    let storage = core.storage();
    if settings.disk_floor_mb > 0 {
        let free = free_disk_bytes(storage.data_dir());
        if free.is_some_and(|free| free < settings.disk_floor_mb * MIB) {
            return Err("The server is nearly out of disk space, so repositories are not synced right now.".to_owned());
        }
    }
    if settings.workspace_storage_mb > 0 {
        let used = storage
            .workspace_stored_bytes(workspace_id)
            .await
            .map_err(|error| format!("The workspace's storage could not be measured: {error}"))?
            .max(0) as u64
            + core
                .workspace_clone_bytes(workspace_id)
                .await
                .map_err(|error| format!("The workspace's repository copies could not be measured: {error}"))?;
        let allowance = settings.workspace_storage_mb * MIB;
        if used >= allowance {
            return Err(format!(
                "This workspace holds {} of its {} allowance, so its repositories are not synced.",
                format_bytes(used),
                format_bytes(allowance)
            ));
        }
    }
    Ok(())
}

/// How long the same warning is not repeated.
const WARN_AGAIN_DAYS: i64 = 30;

/// The share of an allowance worth a warning that this use has reached.
fn warning_level(used: u64, allowance: u64) -> Option<u64> {
    [95, 80]
        .into_iter()
        .find(|level| allowance > 0 && u128::from(used) * 100 >= u128::from(allowance) * u128::from(*level))
}

/// Tells the owners of a workspace that it is at 80 or 95 percent of its storage allowance, with its largest files
/// (V0.12.155). Each level is told once in thirty days.
pub(crate) async fn warn_nearly_full(state: &AppState) -> anyhow::Result<usize> {
    let allowance = state.settings().workspace_storage_mb * MIB;
    if allowance == 0 {
        return Ok(0);
    }
    let since = (Utc::now() - ChronoDuration::days(WARN_AGAIN_DAYS)).to_rfc3339();
    let mut workspaces = BTreeMap::<(String, String), Vec<String>>::new();
    for (workspace_id, name, owner) in state.storage.workspace_owners().await? {
        workspaces.entry((workspace_id, name)).or_default().push(owner);
    }
    let mut told = 0;
    for ((workspace_id, name), owners) in workspaces {
        let used = state.storage.workspace_stored_bytes(&workspace_id).await?.max(0) as u64
            + state.core.workspace_clone_bytes(&workspace_id).await?;
        let Some(level) = warning_level(used, allowance) else {
            continue;
        };
        let title = format!("Storage is {level}% used");
        let largest = state.storage.largest_files(&workspace_id, 3).await?;
        let largest = largest
            .iter()
            .map(|(title, bytes)| format!("{title} ({})", format_bytes(bytes.max(&0).unsigned_abs())))
            .collect::<Vec<_>>()
            .join(", ");
        for owner in owners {
            if state
                .storage
                .was_notified(&owner, &workspace_id, "storage_quota", &title, &since)
                .await?
            {
                continue;
            }
            state
                .storage
                .create_shared_notification(NewSharedNotification {
                    user_id: owner,
                    workspace_id: Some(workspace_id.clone()),
                    notification_type: "storage_quota".to_owned(),
                    title: title.clone(),
                    body: format!(
                        "{name} holds {} of its {} allowance; at the limit nothing more can be added. Largest files: {}.",
                        format_bytes(used),
                        format_bytes(allowance),
                        if largest.is_empty() { "none, the space is taken by repository copies" } else { &largest }
                    ),
                    href: format!("/workspaces/{workspace_id}/evidence"),
                })
                .await?;
            told += 1;
        }
    }
    Ok(told)
}

/// Refuses a new workspace when the person already owns the allowed number.
pub(crate) async fn check_new_workspace(state: &AppState, subject: &AuthenticatedSubject) -> Result<(), ApiError> {
    let limit = state.settings().workspaces_per_person;
    if limit == 0 {
        return Ok(());
    }
    let owned = state
        .storage
        .count_owned_workspaces(&subject.user_id)
        .await
        .map_err(map_storage_error)?;
    if owned >= i64::from(limit) {
        return Err(ApiError::new(
            StatusCode::CONFLICT,
            "workspace_limit",
            format!("You already own {owned} workspaces, which is the limit on this server."),
        ));
    }
    Ok(())
}

/// "1.5 GiB", "300 MiB"
pub(crate) fn format_bytes(bytes: u64) -> String {
    const UNITS: [&str; 4] = ["bytes", "KiB", "MiB", "GiB"];
    let mut value = bytes as f64;
    let mut unit = 0;
    while value >= 1024.0 && unit < UNITS.len() - 1 {
        value /= 1024.0;
        unit += 1;
    }
    if unit == 0 {
        format!("{bytes} bytes")
    } else {
        format!("{value:.1} {}", UNITS[unit])
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_warning_names_the_highest_level_reached() {
        assert_eq!(warning_level(79, 100), None);
        assert_eq!(warning_level(80, 100), Some(80));
        assert_eq!(warning_level(94, 100), Some(80));
        assert_eq!(warning_level(200, 100), Some(95));
        assert_eq!(warning_level(200, 0), None);
    }

    #[test]
    fn sizes_are_written_for_people() {
        assert_eq!(format_bytes(0), "0 bytes");
        assert_eq!(format_bytes(1_536), "1.5 KiB");
        assert_eq!(format_bytes(300 * MIB), "300.0 MiB");
        assert_eq!(format_bytes(5 * 1024 * MIB), "5.0 GiB");
    }

    #[test]
    fn the_data_disk_reports_free_space() {
        let free = free_disk_bytes(&std::env::temp_dir());
        assert!(free.is_some_and(|free| free > 0), "free space was {free:?}");
    }
}
