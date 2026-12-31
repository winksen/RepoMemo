//! What happened at each start and how long after its beginning (V0.15.16), so that a slow start names its cause. One
//! line a step in `start.log`, beside the server's log in the personal edition; no address, name or content goes in it.

use std::{
    fs,
    io::{self, Write},
    path::{Path, PathBuf},
    sync::OnceLock,
    time::{Duration, Instant},
};

use tauri::{AppHandle, Manager};

use crate::local_server;

const FILE: &str = "start.log";
const LIMIT: u64 = 256 * 1024;

static BEGAN: OnceLock<Instant> = OnceLock::new();

/// Marks the beginning; the steps count from here.
pub fn begin() {
    BEGAN.get_or_init(Instant::now);
}

fn folder(app: &AppHandle) -> Option<PathBuf> {
    if local_server::available() {
        local_server::home(app).ok().map(|home| home.join("logs"))
    } else {
        app.path().app_log_dir().ok()
    }
}

fn append(folder: &Path, since: Duration, step: &str) -> io::Result<()> {
    fs::create_dir_all(folder)?;
    let file = folder.join(FILE);
    local_server::rotate(&file, LIMIT, 1)?;
    let mut log = fs::OpenOptions::new().create(true).append(true).open(file)?;
    writeln!(log, "{:>7} ms  {step}", since.as_millis())
}

/// Notes that a step is done. A log that cannot be written never stops a start.
pub fn step(app: &AppHandle, step: &str) {
    let since = BEGAN.get_or_init(Instant::now).elapsed();
    if let Some(folder) = folder(app) {
        if let Err(error) = append(&folder, since, step) {
            eprintln!("The start log could not be written: {error}");
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_step_is_a_line_with_its_time() {
        let folder = std::env::temp_dir().join(format!("repomemo-start-{}", uuid::Uuid::new_v4()));
        append(&folder, Duration::from_millis(12), "configuration read").unwrap();
        append(&folder, Duration::from_secs(2), "window made").unwrap();
        assert_eq!(
            fs::read_to_string(folder.join(FILE)).unwrap(),
            "     12 ms  configuration read\n   2000 ms  window made\n"
        );
        fs::remove_dir_all(folder).unwrap();
    }
}
