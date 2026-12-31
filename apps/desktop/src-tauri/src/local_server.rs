//! The server inside the personal edition (ADR 0010, V0.11.251). It is a program beside the app: started on a free
//! loopback port, waited for, started once more if it stops, and ended with the app. The other builds do not carry it,
//! and everything here then answers that there is no local server.

use std::{
    fs,
    net::TcpListener,
    path::{Path, PathBuf},
    process::{Child, Command, Stdio},
    sync::Mutex,
    thread,
    time::{Duration, Instant},
};

use serde::Serialize;
use sha2::{Digest, Sha256};
use tauri::{AppHandle, Manager, State};

use crate::{
    config::ConfigState, connection, connection::Connection, files::owner_only, local_backups, notice, start_log,
};

const PROGRAM: &str = if cfg!(windows) {
    "repomemo-server.exe"
} else {
    "repomemo-server"
};
/// How long the first start may take: it makes the database.
const START_LIMIT: Duration = Duration::from_secs(30);
/// The log of an earlier run is put aside once it is this large, and this many are kept.
const LOG_LIMIT: u64 = 5 * 1024 * 1024;
const LOGS_KEPT: u32 = 3;
/// Where the system's credential store keeps the secret this computer signs in with (V0.11.254). It is written to no
/// file but the one the server reads and removes on its first start.
const SECRET_SERVICE: &str = "com.repomemo.desktop.local";
const SECRET_ACCOUNT: &str = "device-secret";

/// A long secret from the system's random source.
fn new_secret() -> String {
    format!("{}{}", uuid::Uuid::new_v4().simple(), uuid::Uuid::new_v4().simple())
}

/// What a person can do when the credential store does not answer. On Linux it is a program of the desktop, which a
/// computer may not have.
fn keyring_problem(error: keyring::Error) -> String {
    if cfg!(target_os = "linux") {
        format!(
            "RepoMemo keeps the key to your data in the system's keyring, which did not answer. Install GNOME Keyring or \
             KWallet, sign in to the computer again and retry. ({error})"
        )
    } else {
        error.to_string()
    }
}

/// A secret of this computer kept under `account`, made the first time it is asked for. Answers whether it is new.
pub fn kept_secret(account: &str) -> Result<(String, bool), String> {
    let entry = keyring::Entry::new(SECRET_SERVICE, account).map_err(keyring_problem)?;
    match entry.get_password() {
        Ok(secret) => Ok((secret, false)),
        Err(keyring::Error::NoEntry) => {
            let secret = new_secret();
            entry.set_password(&secret).map_err(keyring_problem)?;
            Ok((secret, true))
        }
        Err(error) => Err(keyring_problem(error)),
    }
}

/// The secret kept for this computer, made on the first run. Answers whether it is new.
fn device_secret() -> Result<(String, bool), String> {
    kept_secret(SECRET_ACCOUNT)
}

/// Leaves the secret for the server to make the owner from, when it is new or there is no owner yet.
fn prepare_bootstrap(home: &Path) -> Result<(), String> {
    let (_, is_new) = device_secret()?;
    let moved = portable().is_some() && moved_here(home, &this_computer());
    if is_new || moved || !home.join("data").exists() {
        leave_device_secret(home)?;
    }
    Ok(())
}

/// Leaves the secret for the next start to give the owner, whatever the database holds: a restored one may come from
/// another computer.
pub fn leave_device_secret(home: &Path) -> Result<(), String> {
    let (secret, _) = device_secret()?;
    fs::create_dir_all(home).map_err(|error| error.to_string())?;
    fs::write(home.join("bootstrap"), secret).map_err(|error| error.to_string())
}

/// A port nothing is listening on, asked of the system. It is never fixed, so no other program can wait on it in advance.
pub fn free_port() -> std::io::Result<u16> {
    Ok(TcpListener::bind(("127.0.0.1", 0))?.local_addr()?.port())
}

/// What to do when the server stops while the app runs: start it once more, and no more than once.
#[derive(Debug, PartialEq, Eq)]
pub enum Next {
    Restart,
    GiveUp,
}

pub fn after_exit(restarts: u32) -> Next {
    if restarts == 0 {
        Next::Restart
    } else {
        Next::GiveUp
    }
}

/// What the server is started with: the personal profile, this port on loopback, and where its data is.
pub fn arguments(port: u16, data: &Path) -> Vec<String> {
    vec![
        "--profile".to_owned(),
        "personal".to_owned(),
        "--bind".to_owned(),
        format!("127.0.0.1:{port}"),
        "--data".to_owned(),
        data.to_string_lossy().into_owned(),
    ]
}

/// Puts a log that has grown past `limit` aside as `.1`, moving older ones along and dropping the oldest of `kept`.
pub fn rotate(log: &Path, limit: u64, kept: u32) -> std::io::Result<()> {
    if fs::metadata(log).map_or(true, |meta| meta.len() <= limit) {
        return Ok(());
    }
    let numbered = |number: u32| {
        let mut name = log.as_os_str().to_owned();
        name.push(format!(".{number}"));
        PathBuf::from(name)
    };
    let _ = fs::remove_file(numbered(kept));
    for number in (1..kept).rev() {
        let _ = fs::rename(numbered(number), numbered(number + 1));
    }
    fs::rename(log, numbered(1))
}

/// A file of this name beside the program makes it a portable copy (V0.11.259): everything is kept in its own folder.
const PORTABLE_MARKER: &str = "portable";

fn portable_folder(program: &Path) -> Option<PathBuf> {
    let folder = program.parent()?;
    folder.join(PORTABLE_MARKER).is_file().then(|| folder.to_path_buf())
}

fn portable() -> Option<PathBuf> {
    portable_folder(&std::env::current_exe().ok()?)
}

/// Whether this copy runs from its own folder rather than being installed.
pub fn is_portable() -> bool {
    portable().is_some()
}

/// Whether this copy was last used by another person or on another computer, whose credential store holds another
/// secret. It is noted, so the answer is yes once after each move.
fn moved_here(home: &Path, here: &str) -> bool {
    let note = home.join("computer");
    let moved = fs::read_to_string(&note).map_or(true, |was| was.trim() != here);
    if moved {
        let _ = fs::create_dir_all(home);
        let _ = fs::write(note, here);
    }
    moved
}

fn this_computer() -> String {
    let named = |name: &str| std::env::var(name).unwrap_or_default();
    format!("{}/{}", named("COMPUTERNAME"), named("USERNAME"))
}

/// Where the personal edition keeps everything: `%LOCALAPPDATA%\RepoMemo` on Windows, `~/.local/share/RepoMemo` on
/// Linux, or a portable copy's own folder.
/// The data folder is `data` inside it; its log and secrets are beside that, because the server takes a data folder that
/// holds nothing but its own files.
pub fn home(app: &AppHandle) -> Result<PathBuf, String> {
    if let Some(folder) = portable() {
        return Ok(folder);
    }
    Ok(app
        .path()
        .local_data_dir()
        .map_err(|error| error.to_string())?
        .join("RepoMemo"))
}

fn program() -> Option<PathBuf> {
    let beside = std::env::current_exe().ok()?.parent()?.join(PROGRAM);
    beside.is_file().then_some(beside)
}

/// The server beside the app, ready to be given arguments. No setting of a server this person runs for other work
/// reaches it, and it opens no console window.
pub fn server_command() -> Result<Command, String> {
    let mut command = Command::new(program().ok_or("This build of the app does not carry a server.")?);
    command.stdin(Stdio::null());
    for (name, _) in std::env::vars_os() {
        if name.to_string_lossy().starts_with("REPOMEMO_") {
            command.env_remove(name);
        }
    }
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        // CREATE_NO_WINDOW: the server is a console program.
        command.creation_flags(0x0800_0000);
    }
    Ok(command)
}

/// Whether this build carries a server, so *On this computer* can be offered.
pub fn available() -> bool {
    program().is_some()
}

#[derive(Default)]
pub struct LocalServer(Mutex<Running>);

#[derive(Default)]
struct Running {
    child: Option<Child>,
    port: Option<u16>,
    /// What this run's server was given to prove it is ours; new at every start.
    proof_key: String,
    restarts: u32,
    /// The app stopped it, so its ending is expected.
    stopping: bool,
    /// Counts the stops, so that the thread watching an earlier run leaves a later one alone.
    generation: u32,
    /// Why it is not running, when it should be.
    failed: Option<String>,
    #[cfg(windows)]
    job: Option<job::Job>,
}

impl Running {
    fn spawn(&mut self, home: &Path, port: u16) -> Result<(), String> {
        let mut command = server_command()?;
        // Everything of the person's is under this folder: the data, the logs, the backups and the first secret.
        owner_only(home).map_err(|error| error.to_string())?;
        let logs = home.join("logs");
        fs::create_dir_all(&logs).map_err(|error| error.to_string())?;
        let log = logs.join("server.log");
        let _ = rotate(&log, LOG_LIMIT, LOGS_KEPT);
        let output = fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(&log)
            .map_err(|error| error.to_string())?;
        let errors = output.try_clone().map_err(|error| error.to_string())?;
        command
            .args(arguments(port, &home.join("data")))
            .current_dir(home)
            .stdout(output)
            .stderr(errors)
            // The app holds the other end: the server stops when it closes, however the app ended (macOS and Linux have
            // no job object for that).
            .stdin(Stdio::piped())
            .env("REPOMEMO_EXIT_WITH_APP", "1")
            .env("REPOMEMO_BACKUP_DIR", local_backups::folder(home))
            .env("REPOMEMO_BACKUP_KEY", local_backups::key()?);
        self.proof_key = new_secret();
        command.env("REPOMEMO_LOCAL_PROOF_KEY", &self.proof_key);
        let bootstrap = home.join("bootstrap");
        if bootstrap.is_file() {
            command.env("REPOMEMO_BOOTSTRAP_SECRET_FILE", bootstrap);
        }
        let child = command
            .spawn()
            .map_err(|error| format!("The server could not be started: {error}"))?;
        #[cfg(windows)]
        {
            if self.job.is_none() {
                self.job = job::Job::new();
            }
            if let Some(job) = &self.job {
                job.add(&child);
            }
        }
        self.child = Some(child);
        self.port = Some(port);
        self.failed = None;
        Ok(())
    }
}

/// Ends the server: as the app closes, or before its program, data or settings change. Says whether one was running.
pub fn stop(app: &AppHandle) -> bool {
    let Some(server) = app.try_state::<LocalServer>() else {
        return false;
    };
    let Ok(mut running) = server.0.lock() else {
        return false;
    };
    running.stopping = true;
    running.generation = running.generation.wrapping_add(1);
    let Some(mut child) = running.child.take() else {
        return false;
    };
    let _ = child.kill();
    let _ = child.wait();
    true
}

fn watch(app: AppHandle, home: PathBuf, generation: u32) {
    thread::spawn(move || loop {
        thread::sleep(Duration::from_millis(500));
        let server = app.state::<LocalServer>();
        let Ok(mut running) = server.0.lock() else {
            return;
        };
        if running.stopping || running.generation != generation {
            return;
        }
        let ended = match running.child.as_mut() {
            Some(child) => matches!(child.try_wait(), Ok(Some(_))),
            None => return,
        };
        if !ended {
            continue;
        }
        running.child = None;
        let port = running.port.unwrap_or_default();
        let restarted = match after_exit(running.restarts) {
            Next::Restart => {
                running.restarts += 1;
                running.spawn(&home, port)
            }
            Next::GiveUp => Err("The server stopped again.".to_owned()),
        };
        match restarted {
            Ok(()) => {
                drop(running);
                let _ = notice::notify(
                    app.clone(),
                    "RepoMemo started its server again".to_owned(),
                    "It had stopped. If this happens again, open the logs.".to_owned(),
                );
            }
            Err(reason) => {
                running.failed = Some(reason);
                return;
            }
        }
    });
}

/// What our server answers a challenge with (`personal.rs` in the server computes the same).
fn proof_of(key: &str, challenge: &str) -> String {
    hex::encode(Sha256::digest(format!("{key}:{challenge}").as_bytes()))
}

/// Whether what answers at `origin` is the server this app started: it has to know the key that went to that process and
/// no other. A program that took the port first, or after the server stopped, does not (V0.11.276).
async fn is_our_server(app: &AppHandle, client: &reqwest::Client, origin: &str) -> bool {
    let key = app
        .state::<LocalServer>()
        .0
        .lock()
        .map(|running| running.proof_key.clone())
        .unwrap_or_default();
    if key.is_empty() {
        return false;
    }
    let challenge = new_secret();
    let Ok(response) = client
        .get(format!("{origin}/v1/local/proof?challenge={challenge}"))
        .send()
        .await
    else {
        return false;
    };
    if !response.status().is_success() {
        return false;
    }
    let Ok(bytes) = response.bytes().await else {
        return false;
    };
    serde_json::from_slice::<serde_json::Value>(&bytes)
        .is_ok_and(|answer| answer["proof"].as_str() == Some(proof_of(&key, &challenge).as_str()))
}

async fn wait_until_healthy(app: &AppHandle, origin: &str) -> Result<(), String> {
    let client = reqwest::Client::builder()
        .no_proxy()
        .timeout(Duration::from_secs(2))
        .build()
        .map_err(|error| error.to_string())?;
    let started = Instant::now();
    while started.elapsed() < START_LIMIT {
        if is_our_server(app, &client, origin).await {
            return Ok(());
        }
        let gave_up = app
            .state::<LocalServer>()
            .0
            .lock()
            .ok()
            .and_then(|running| running.failed.clone());
        if let Some(reason) = gave_up {
            return Err(reason);
        }
        tokio::time::sleep(Duration::from_millis(250)).await;
    }
    Err("The server did not answer within 30 seconds.".to_owned())
}

#[derive(Serialize)]
pub struct LocalStatus {
    /// This build carries a server.
    available: bool,
    running: bool,
    /// Why it is not running, when it was started and stopped.
    problem: Option<String>,
}

#[tauri::command]
pub fn local_server_status(server: State<'_, LocalServer>) -> LocalStatus {
    let (running, problem) = server
        .0
        .lock()
        .map(|running| (running.child.is_some(), running.failed.clone()))
        .unwrap_or((false, None));
    LocalStatus {
        available: available(),
        running,
        problem,
    }
}

/// Starts the server if it is not running, waits until it answers, points this window at it and says where it is.
#[tauri::command]
pub async fn start_local_server(app: AppHandle) -> Result<String, String> {
    let home = home(&app)?;
    let port = {
        let server = app.state::<LocalServer>();
        let mut running = server.0.lock().map_err(|_| "state is locked".to_owned())?;
        match (running.child.is_some(), running.port) {
            (true, Some(port)) => port,
            _ => {
                // The port of an earlier run is taken again when it is still free, so the page's address stays good.
                let port = match running
                    .port
                    .filter(|port| TcpListener::bind(("127.0.0.1", *port)).is_ok())
                {
                    Some(port) => port,
                    None => free_port().map_err(|error| error.to_string())?,
                };
                prepare_bootstrap(&home)?;
                running.restarts = 0;
                running.stopping = false;
                running.spawn(&home, port)?;
                watch(app.clone(), home.clone(), running.generation);
                start_log::step(&app, "server on this computer started");
                port
            }
        }
    };
    let origin = format!("http://127.0.0.1:{port}");
    wait_until_healthy(&app, &origin).await?;
    start_log::step(&app, "server on this computer answered");
    // The server removes it once read; nothing of it is left either way.
    let _ = fs::remove_file(home.join("bootstrap"));
    connection::use_local(&app, &app.state::<Connection>(), &app.state::<ConfigState>(), &origin)?;
    Ok(origin)
}

/// Signs in to the server on this computer with the secret kept for it, and keeps the session where the page looks for
/// one. Answers `signed-in`, or `password` when the lock is on and none was given. The page never sees the secret.
#[tauri::command]
pub async fn local_sign_in(app: AppHandle, password: Option<String>) -> Result<&'static str, String> {
    let origin = app
        .state::<Connection>()
        .current_origin_or_none()
        .ok_or("The server on this computer is not running.")?;
    // A session of an earlier run must not get past the lock.
    connection::drop_local_session(&app.state::<Connection>())?;
    let (secret, _) = device_secret()?;
    let asked = password.is_some();
    let body = serde_json::to_vec(&serde_json::json!({ "device_secret": secret, "password": password }))
        .map_err(|error| error.to_string())?;
    let client = reqwest::Client::builder()
        .no_proxy()
        .timeout(Duration::from_secs(30))
        .build()
        .map_err(|error| error.to_string())?;
    // Asked just before the secret goes: the server may have stopped, and something else taken its port.
    if !is_our_server(&app, &client, &origin).await {
        return Err(
            "What answers on this computer is not RepoMemo's server. Quit the app and open it again.".to_owned(),
        );
    }
    let response = client
        .post(format!("{origin}/v1/local/session"))
        .header("content-type", "application/json")
        .body(body)
        .send()
        .await
        .map_err(|error| format!("The server did not answer: {error}"))?;
    match response.status().as_u16() {
        200 => {}
        403 if !asked => return Ok("password"),
        403 => return Err("That password is not right.".to_owned()),
        429 => return Err("Too many tries. Wait a minute.".to_owned()),
        status => return Err(format!("The server on this computer refused to sign in ({status}).")),
    }
    let bytes = response.bytes().await.map_err(|error| error.to_string())?;
    let session: serde_json::Value = serde_json::from_slice(&bytes).map_err(|error| error.to_string())?;
    let token = session["refresh_token"]
        .as_str()
        .ok_or("The server's answer had no session.")?;
    connection::keep_local_session(&app.state::<Connection>(), token)?;
    Ok("signed-in")
}

/// Opens the folder of the server's log, for the person to read or send.
#[tauri::command]
pub fn open_local_logs(app: AppHandle) -> Result<(), String> {
    let logs = home(&app)?.join("logs");
    let program = if cfg!(windows) {
        "explorer"
    } else if cfg!(target_os = "macos") {
        "open"
    } else {
        "xdg-open"
    };
    Command::new(program)
        .arg(logs)
        .spawn()
        .map(|_| ())
        .map_err(|error| error.to_string())
}

/// A Windows job that ends every process in it when its last handle closes, which happens when the app ends, however it
/// ends: a crash of the app does not leave the server running.
#[cfg(windows)]
mod job {
    use std::{mem::size_of, os::windows::io::AsRawHandle, process::Child, ptr};

    use windows_sys::Win32::{
        Foundation::{CloseHandle, HANDLE},
        System::JobObjects::{
            AssignProcessToJobObject, CreateJobObjectW, JobObjectExtendedLimitInformation, SetInformationJobObject,
            JOBOBJECT_EXTENDED_LIMIT_INFORMATION, JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE,
        },
    };

    pub struct Job(HANDLE);

    // SAFETY: a job handle is a value the system accepts from any thread.
    unsafe impl Send for Job {}

    impl Job {
        pub fn new() -> Option<Self> {
            // SAFETY: no name and default security are allowed; the handle is checked and closed on drop.
            let handle = unsafe { CreateJobObjectW(ptr::null(), ptr::null()) };
            if handle.is_null() {
                return None;
            }
            let job = Self(handle);
            // SAFETY: the structure is plain data, for which all zeroes means "no limit".
            let mut limits: JOBOBJECT_EXTENDED_LIMIT_INFORMATION = unsafe { std::mem::zeroed() };
            limits.BasicLimitInformation.LimitFlags = JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE;
            // SAFETY: the pointer and the length describe `limits`, which outlives the call.
            let set = unsafe {
                SetInformationJobObject(
                    job.0,
                    JobObjectExtendedLimitInformation,
                    ptr::from_ref(&limits).cast(),
                    size_of::<JOBOBJECT_EXTENDED_LIMIT_INFORMATION>() as u32,
                )
            };
            (set != 0).then_some(job)
        }

        pub fn add(&self, child: &Child) -> bool {
            // SAFETY: both handles are open: the job's is ours and the child's lives as long as `child`.
            unsafe { AssignProcessToJobObject(self.0, child.as_raw_handle() as HANDLE) != 0 }
        }
    }

    impl Drop for Job {
        fn drop(&mut self) {
            // SAFETY: the handle was made by `new` and is closed once.
            unsafe { CloseHandle(self.0) };
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The same value the server's own test expects.
    #[test]
    fn the_proof_is_the_one_the_server_computes() {
        assert_eq!(
            proof_of("key", "challenge"),
            "f910ecf0c0d13cb9ba331f45b38383490b2452ec6461522e9d18e6f09d022fd2"
        );
    }

    #[test]
    fn a_free_port_can_be_listened_on() {
        let port = free_port().unwrap();
        assert_ne!(port, 0);
        TcpListener::bind(("127.0.0.1", port)).unwrap();
    }

    #[test]
    fn a_marker_beside_the_program_makes_it_portable() {
        let folder = std::env::temp_dir().join(format!("repomemo-portable-{}", uuid::Uuid::new_v4()));
        fs::create_dir_all(&folder).unwrap();
        let program = folder.join("repomemo-desktop.exe");
        assert_eq!(portable_folder(&program), None);
        fs::write(folder.join(PORTABLE_MARKER), "").unwrap();
        assert_eq!(portable_folder(&program), Some(folder.clone()));

        // Carried to another computer, it gives that computer's secret to its owner once.
        assert!(moved_here(&folder, "one/ana"));
        assert!(!moved_here(&folder, "one/ana"));
        assert!(moved_here(&folder, "two/ana"));
        let _ = fs::remove_dir_all(folder);
    }

    #[test]
    fn a_secret_is_long_and_never_the_same() {
        let first = new_secret();
        assert_eq!(first.len(), 64);
        assert!(first.chars().all(|character| character.is_ascii_hexdigit()));
        assert_ne!(first, new_secret());
    }

    #[test]
    fn the_server_is_started_again_once() {
        assert_eq!(after_exit(0), Next::Restart);
        assert_eq!(after_exit(1), Next::GiveUp);
        assert_eq!(after_exit(7), Next::GiveUp);
    }

    #[test]
    fn the_server_is_told_the_profile_the_port_and_the_folder() {
        assert_eq!(
            arguments(50_123, Path::new("C:/home/data")),
            [
                "--profile",
                "personal",
                "--bind",
                "127.0.0.1:50123",
                "--data",
                "C:/home/data"
            ]
        );
    }

    #[test]
    fn a_large_log_is_put_aside_and_only_a_few_are_kept() {
        let folder = std::env::temp_dir().join(format!("repomemo-logs-{}", uuid::Uuid::new_v4()));
        fs::create_dir_all(&folder).unwrap();
        let log = folder.join("server.log");
        for round in 0..5 {
            fs::write(&log, format!("round {round} {}", "x".repeat(32))).unwrap();
            rotate(&log, 16, 3).unwrap();
        }
        assert!(!log.exists());
        let read = |name: &str| fs::read_to_string(folder.join(name)).unwrap();
        assert!(read("server.log.1").starts_with("round 4"));
        assert!(read("server.log.3").starts_with("round 2"));
        assert!(!folder.join("server.log.4").exists());

        fs::write(&log, "small").unwrap();
        rotate(&log, 16, 3).unwrap();
        assert!(log.exists(), "a small log is left where it is");
        let _ = fs::remove_dir_all(folder);
    }
}
