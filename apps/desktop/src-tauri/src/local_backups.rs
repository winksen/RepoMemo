//! Backups of the personal edition (V0.11.256). The server makes them daily and seals them with a key this computer
//! keeps in its credential store; the person chooses the folder, can save a copy of the key, and can put a backup back.

use std::{
    fs,
    path::{Path, PathBuf},
};

use serde::{Deserialize, Serialize};
use tauri::AppHandle;
use tauri_plugin_dialog::DialogExt;

use crate::{files::write_whole, local_server};

const KEY_ACCOUNT: &str = "backup-key";
/// What the person chose, beside the data folder and outside every backup.
const SETTINGS_FILE: &str = "local.json";

#[derive(Debug, Default, Serialize, Deserialize)]
#[serde(default)]
struct Settings {
    backup_dir: Option<PathBuf>,
    /// The person has been told that a backup cannot be read without its key.
    key_told: bool,
    /// The person has been told that closing the window leaves the app in the tray (V0.11.257).
    tray_told: bool,
}

/// Whether this is the first time the window goes to the tray; it is noted, so the answer is yes once.
pub fn first_time_in_tray(home: &Path) -> bool {
    if settings(home).tray_told {
        return false;
    }
    change_settings(home, |settings| settings.tray_told = true).is_ok()
}

fn settings(home: &Path) -> Settings {
    fs::read(home.join(SETTINGS_FILE))
        .ok()
        .and_then(|bytes| serde_json::from_slice(&bytes).ok())
        .unwrap_or_default()
}

fn change_settings(home: &Path, change: impl FnOnce(&mut Settings)) -> Result<(), String> {
    let mut settings = settings(home);
    change(&mut settings);
    let bytes = serde_json::to_vec_pretty(&settings).map_err(|error| error.to_string())?;
    fs::create_dir_all(home).map_err(|error| error.to_string())?;
    write_whole(&home.join(SETTINGS_FILE), &bytes).map_err(|error| error.to_string())
}

/// Where backups go: the folder the person chose, or `backups` beside the data. A chosen folder that is not there (a
/// drive that is unplugged) must not keep the app from starting, so the usual one stands in for it.
pub fn folder(home: &Path) -> PathBuf {
    settings(home)
        .backup_dir
        .filter(|chosen| chosen.is_dir())
        .unwrap_or_else(|| home.join("backups"))
}

/// The key backups are sealed with, made the first time.
pub fn key() -> Result<String, String> {
    local_server::kept_secret(KEY_ACCOUNT).map(|(key, _)| key)
}

/// A folder the server names a backup: nothing that could reach out of the backup folder.
fn is_backup_name(name: &str) -> bool {
    name.starts_with("backup-")
        && name.len() <= 64
        && name
            .chars()
            .all(|character| character.is_ascii_alphanumeric() || matches!(character, '-' | '_'))
}

/// The backups in a folder, newest first: their names carry the time they were made.
fn backups_in(folder: &Path) -> Vec<String> {
    let mut names: Vec<String> = fs::read_dir(folder)
        .into_iter()
        .flatten()
        .filter_map(Result::ok)
        .filter(|entry| entry.path().is_dir())
        .filter_map(|entry| entry.file_name().into_string().ok())
        .filter(|name| is_backup_name(name))
        .collect();
    names.sort_by(|a, b| b.cmp(a));
    names
}

#[derive(Serialize)]
pub struct Backups {
    folder: String,
    /// The chosen folder is not there, so the usual one is used.
    missing: bool,
    backups: Vec<String>,
    key_told: bool,
}

#[tauri::command]
pub fn local_backups(app: AppHandle) -> Result<Backups, String> {
    let home = local_server::home(&app)?;
    let settings = settings(&home);
    let used = folder(&home);
    Ok(Backups {
        missing: settings.backup_dir.is_some_and(|chosen| chosen != used),
        backups: backups_in(&used),
        folder: used.display().to_string(),
        key_told: settings.key_told,
    })
}

/// Asks for a folder and sends later backups there. The server is stopped, to take the new folder when it starts again.
#[tauri::command]
pub async fn choose_backup_folder(app: AppHandle) -> Result<bool, String> {
    let Some(chosen) = app.dialog().file().blocking_pick_folder() else {
        return Ok(false);
    };
    let chosen = chosen.into_path().map_err(|error| error.to_string())?;
    let home = local_server::home(&app)?;
    if chosen.starts_with(home.join("data")) {
        return Err("Choose a folder outside RepoMemo's data.".to_owned());
    }
    change_settings(&home, |settings| settings.backup_dir = Some(chosen))?;
    local_server::stop(&app);
    Ok(true)
}

/// Saves a copy of the backup key where the person chooses.
#[tauri::command]
pub async fn export_backup_key(app: AppHandle) -> Result<bool, String> {
    let Some(chosen) = app
        .dialog()
        .file()
        .set_file_name("repomemo-backup-key.txt")
        .blocking_save_file()
    else {
        return Ok(false);
    };
    let path = chosen.into_path().map_err(|error| error.to_string())?;
    fs::write(&path, format!("{}\n", key()?))
        .map_err(|error| format!("The key could not be saved to {}: {error}", path.display()))?;
    change_settings(&local_server::home(&app)?, |settings| settings.key_told = true)?;
    Ok(true)
}

#[tauri::command]
pub fn backup_key_told(app: AppHandle) -> Result<(), String> {
    change_settings(&local_server::home(&app)?, |settings| settings.key_told = true)
}

/// Puts a backup back: the server is stopped, the backup is restored over the data (which is kept beside it), and the
/// next start signs this computer in to it. `key` is for a backup made on another computer.
#[tauri::command]
pub async fn restore_local_backup(app: AppHandle, name: String, key: Option<String>) -> Result<String, String> {
    if !is_backup_name(&name) {
        return Err("That is not a backup.".to_owned());
    }
    let home = local_server::home(&app)?;
    let source = folder(&home).join(&name);
    let key = match key.map(|key| key.trim().to_owned()).filter(|key| !key.is_empty()) {
        Some(key) => key,
        None => self::key()?,
    };
    let mut command = local_server::server_command()?;
    command
        .arg("restore-backup")
        .arg(source)
        .arg("--data")
        .arg(home.join("data"))
        .env("REPOMEMO_BACKUP_KEY", key);
    local_server::stop(&app);
    let output = tauri::async_runtime::spawn_blocking(move || command.output())
        .await
        .map_err(|error| error.to_string())?
        .map_err(|error| format!("The restore could not be started: {error}"))?;
    let said = |bytes: &[u8]| {
        String::from_utf8_lossy(bytes)
            .lines()
            .rev()
            .find(|line| !line.trim().is_empty())
            .map(str::to_owned)
    };
    if !output.status.success() {
        return Err(said(&output.stderr).unwrap_or_else(|| "The restore failed.".to_owned()));
    }
    local_server::leave_device_secret(&home)?;
    Ok(said(&output.stdout).unwrap_or_else(|| "The backup was restored.".to_owned()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_tray_is_explained_once() {
        let home = std::env::temp_dir().join(format!("repomemo-home-{}", uuid::Uuid::new_v4()));
        assert!(first_time_in_tray(&home));
        assert!(!first_time_in_tray(&home));
        let _ = fs::remove_dir_all(home);
    }

    #[test]
    fn only_a_backups_own_name_is_restored() {
        assert!(is_backup_name("backup-20261210-101500"));
        assert!(!is_backup_name("backup-../data"));
        assert!(!is_backup_name("backup-a\\b"));
        assert!(!is_backup_name("data"));
    }

    #[test]
    fn backups_are_listed_newest_first_from_the_chosen_folder() {
        let home = std::env::temp_dir().join(format!("repomemo-home-{}", uuid::Uuid::new_v4()));
        let chosen = home.join("elsewhere");
        for name in ["backup-20261201-000000", "backup-20261209-000000", "notes"] {
            fs::create_dir_all(chosen.join(name)).unwrap();
        }
        assert_eq!(folder(&home), home.join("backups"));
        change_settings(&home, |settings| settings.backup_dir = Some(chosen.clone())).unwrap();
        assert_eq!(folder(&home), chosen);
        assert_eq!(
            backups_in(&chosen),
            ["backup-20261209-000000", "backup-20261201-000000"]
        );

        // The drive is gone: the usual folder stands in.
        fs::remove_dir_all(&chosen).unwrap();
        assert_eq!(folder(&home), home.join("backups"));
        let _ = fs::remove_dir_all(home);
    }
}
