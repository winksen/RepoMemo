//! The personal edition (ADR 0010, V0.11.249): the server the desktop app runs for one person, on this computer only.
//!
//! `REPOMEMO_PROFILE=personal`, or `--profile personal`, fixes the settings that make that safe: the address is
//! `127.0.0.1` and nothing else, registration is closed, no mail is sent, no address list makes administrators and the
//! setup pages never appear. The one account, the owner, is made on the first start from a file the app leaves
//! (`REPOMEMO_BOOTSTRAP_SECRET_FILE`), which is then removed.

use std::{
    net::{IpAddr, Ipv4Addr, SocketAddr},
    path::{Path, PathBuf},
};

use anyhow::{bail, Context, Result};
use axum::{
    extract::{Query, State},
    http::{header, HeaderMap},
    Json,
};
use rand_core::{OsRng, RngCore};
use repomemo_storage::StorageEngine;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

use crate::{
    access_control::SessionSubject,
    auth::{hash_password, issue_session, validate_password, verify_password},
    config::ServerConfig,
    security::{too_many_requests, wait_text, Quota},
    ApiError, AppState, TokenResponse,
};

/// The owner's address. Nothing is ever sent to it; it names the account, and a workspace moved to a team server keeps it
/// as its author.
pub(crate) const OWNER_EMAIL: &str = "owner@repomemo.local";

/// What the bootstrap file must hold at the least: a long random secret, not a word somebody typed.
const MIN_SECRET_CHARS: usize = 32;

/// Reads `--profile`, `--bind` and `--data` into the settings they stand for. The desktop app starts the server with
/// them; call this before anything reads the environment.
pub fn apply_arguments(arguments: &[String]) -> Result<(), String> {
    for (name, value) in parse_arguments(arguments)? {
        std::env::set_var(name, value);
    }
    Ok(())
}

fn parse_arguments(arguments: &[String]) -> Result<Vec<(&'static str, String)>, String> {
    let mut settings = Vec::new();
    let mut rest = arguments.iter();
    while let Some(argument) = rest.next() {
        let name = match argument.as_str() {
            "--profile" => "REPOMEMO_PROFILE",
            "--bind" => "REPOMEMO_SERVER_ADDR",
            "--data" => "REPOMEMO_SERVER_DATA_DIR",
            _ => continue,
        };
        match rest.next() {
            Some(value) if !value.starts_with("--") => settings.push((name, value.clone())),
            _ => return Err(format!("{argument} needs a value")),
        }
    }
    Ok(settings)
}

/// `restore-backup <backup folder> --data <data folder>` (V0.11.256): puts a backup in place of the data. The app runs it
/// with its server stopped. The data that was there is kept beside it.
pub fn restore_command(arguments: &[String]) -> i32 {
    let Some(source) = arguments.first().filter(|argument| !argument.starts_with("--")) else {
        eprintln!("restore-backup needs the folder of a backup.");
        return 2;
    };
    let outcome = tokio::runtime::Runtime::new()
        .context("the restore could not be started")
        .and_then(|runtime| runtime.block_on(restore_over_data(Path::new(source))));
    match outcome {
        Ok(message) => {
            println!("{message}");
            0
        }
        Err(error) => {
            eprintln!("The restore failed: {}", format!("{error:#}").replace('\n', " "));
            1
        }
    }
}

async fn restore_over_data(source: &Path) -> Result<String> {
    let data = data_folder()?;
    let home = data.parent().context("The data folder has no parent folder.")?;
    let name = source
        .file_name()
        .and_then(|name| name.to_str())
        .context("That is not the folder of a backup.")?;
    let key = crate::config::env_secret("REPOMEMO_BACKUP_KEY")?.map(std::sync::Arc::<str>::from);
    // Left over from a restore that was cut off.
    for leftover in ["data.restored", "data.restored.restoring"] {
        let _ = std::fs::remove_dir_all(home.join(leftover));
    }
    let restored = crate::backup::restore_into(source, name, key, None, home, "data.restored", None).await?;
    let stamp = chrono::Utc::now().format("%Y%m%d-%H%M%S").to_string();
    let aside = swap_in(&data, &home.join("data.restored"), &stamp)?;
    let kept = aside.map_or_else(String::new, |aside| {
        format!(" What was there before is in {}.", aside.display())
    });
    Ok(format!("Restored {name}: {}.{kept}", restored.holds))
}

/// Puts `restored` where `data` is, keeping what was there as `data.before-<stamp>`. If the second move fails, the
/// first is undone, so there is always a data folder to start with.
fn swap_in(data: &Path, restored: &Path, stamp: &str) -> Result<Option<PathBuf>> {
    let aside = data
        .exists()
        .then(|| data.with_file_name(format!("data.before-{stamp}")));
    if let Some(aside) = &aside {
        std::fs::rename(data, aside).context("the current data could not be put aside")?;
    }
    if let Err(error) = std::fs::rename(restored, data) {
        if let Some(aside) = &aside {
            let _ = std::fs::rename(aside, data);
        }
        return Err(error).context("the restored data could not be put in place");
    }
    Ok(aside)
}

/// Whether the personal profile is asked for.
pub(crate) fn is_personal() -> Result<bool> {
    match std::env::var("REPOMEMO_PROFILE")
        .unwrap_or_default()
        .trim()
        .to_ascii_lowercase()
        .as_str()
    {
        "" | "team" => Ok(false),
        "personal" => Ok(true),
        other => bail!("REPOMEMO_PROFILE is `personal` or `team`, not `{other}`"),
    }
}

/// The personal edition answers this computer only.
pub(crate) fn check_address(address: SocketAddr) -> Result<()> {
    if address.ip() != IpAddr::V4(Ipv4Addr::LOCALHOST) {
        bail!("The personal profile listens on 127.0.0.1 only, not {address}.");
    }
    Ok(())
}

/// The data folder, which the personal profile takes anywhere, but always whole.
fn data_folder() -> Result<PathBuf> {
    let value = std::env::var("REPOMEMO_SERVER_DATA_DIR").unwrap_or_default();
    let folder = PathBuf::from(value.trim());
    if !folder.is_absolute() {
        bail!("The personal profile needs the full path of its data folder (--data, or REPOMEMO_SERVER_DATA_DIR).");
    }
    Ok(folder)
}

/// Where environments live under the personal profile: beside the data folder the app chose, instead of `workspace-data`.
pub(crate) fn environments_root() -> Option<PathBuf> {
    if !is_personal().unwrap_or(false) {
        return None;
    }
    data_folder().ok()?.parent().map(Path::to_path_buf)
}

/// The key sessions are signed with. A team server is given one; the personal edition makes its own on the first start
/// and keeps it beside the data folder (the data folder itself holds the environment and nothing else).
pub(crate) fn session_secret() -> Result<String> {
    let folder = data_folder()?;
    let parent = folder.parent().context("The data folder has no parent folder.")?;
    kept_secret(&parent.join("secrets").join("session-key"))
}

fn kept_secret(path: &Path) -> Result<String> {
    match std::fs::read_to_string(path) {
        Ok(text) if text.trim().len() >= MIN_SECRET_CHARS => return Ok(text.trim().to_owned()),
        Ok(_) => {}
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
        Err(error) => return Err(error).with_context(|| format!("{} could not be read", path.display())),
    }
    let secret = random_secret();
    if let Some(folder) = path.parent() {
        std::fs::create_dir_all(folder).with_context(|| format!("{} could not be made", folder.display()))?;
    }
    std::fs::write(path, &secret).with_context(|| format!("{} could not be written", path.display()))?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(path, std::fs::Permissions::from_mode(0o600))?;
    }
    Ok(secret)
}

fn random_secret() -> String {
    let mut bytes = [0_u8; 32];
    OsRng.fill_bytes(&mut bytes);
    hex::encode(bytes)
}

/// LM Studio and a llama.cpp server on their usual ports, which the personal edition may reach besides what every server
/// may. They are named one by one: `*` would open much more than this computer's model servers.
const LOCAL_MODEL_HOSTS: [&str; 4] = ["127.0.0.1:1234", "localhost:1234", "127.0.0.1:8080", "localhost:8080"];

fn default_ai_hosts() -> Vec<String> {
    let local = LOCAL_MODEL_HOSTS.map(str::to_owned);
    repomemo_ai::default_allowed_hosts()
        .iter()
        .cloned()
        .chain(local)
        .collect()
}

/// Sets what the profile fixes, whatever the environment says.
pub(crate) fn apply(config: &mut ServerConfig) -> Result<()> {
    check_address(config.bind_address)?;
    if config.data_dir.is_none() {
        bail!("The personal profile needs a data folder (--data, or REPOMEMO_SERVER_DATA_DIR).");
    }
    config.personal = true;
    config.allow_registration = false;
    config.setup_wizard = false;
    config.system_admin_emails = Vec::new();
    config.smtp_allowed_hosts = Vec::new();
    config.public_url = None;
    config.public_publishing = false;
    config.trust_proxy = false;
    config.trusted_proxies = Vec::new();
    if std::env::var_os("REPOMEMO_AI_ALLOWED_HOSTS").is_none() {
        config.ai_allowed_hosts = Some(default_ai_hosts());
    }
    // A backup every day, two weeks of them.
    if std::env::var_os("REPOMEMO_BACKUP_INTERVAL_HOURS").is_none() {
        config.backup_interval_hours = 24;
    }
    if std::env::var_os("REPOMEMO_BACKUP_KEEP").is_none() {
        config.backup_keep = 14;
    }
    // Sized for one person, unless the operator chose a number.
    if std::env::var_os("REPOMEMO_INDEX_CONCURRENCY").is_none() {
        config.index_concurrency = 1;
    }
    if std::env::var_os("REPOMEMO_DOCUMENT_READERS").is_none() {
        config.document_readers = 2;
    }
    Ok(())
}

/// The desktop app's own pages, as the system's web views name them.
const APP_ORIGINS: [&str; 3] = ["http://tauri.localhost", "https://tauri.localhost", "tauri://localhost"];

/// Tries of the device secret the server takes in a minute, right or wrong.
const SESSIONS_PER_MINUTE: u32 = 10;

fn hash_secret(secret: &str) -> String {
    hex::encode(Sha256::digest(secret.trim().as_bytes()))
}

/// A browser says which page a request comes from. Only the app's pages may ask, or a caller that is no browser and
/// says nothing: a web page the person is visiting cannot even try a secret.
fn from_the_app(headers: &HeaderMap) -> bool {
    match headers.get(header::ORIGIN) {
        None => true,
        Some(origin) => origin.to_str().is_ok_and(|origin| APP_ORIGINS.contains(&origin)),
    }
}

#[derive(Deserialize)]
pub(crate) struct LocalSessionRequest {
    device_secret: String,
    /// Asked for when the lock is on.
    #[serde(default)]
    password: Option<String>,
}

/// `POST /v1/local/session` (V0.11.253): the personal edition's sign-in. The app presents the device secret it keeps and
/// gets the same session as a sign-in. The route exists in the personal profile only.
pub(crate) async fn local_session(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(request): Json<LocalSessionRequest>,
) -> Result<Json<TokenResponse>, ApiError> {
    if !from_the_app(&headers) {
        tracing::warn!(target: "audit", "Device sign-in refused: it did not come from the app");
        return Err(ApiError::forbidden_because(
            "Only the app on this computer signs in this way.",
        ));
    }
    state
        .guards
        .auth
        .check("local-session", Quota::per_minute(SESSIONS_PER_MINUTE))
        .map_err(|wait| {
            too_many_requests(
                format!("Too many sign-in attempts. Try again in {}.", wait_text(wait)),
                wait,
            )
        })?;
    let user_id = state
        .storage
        .device_secret_user(&hash_secret(&request.device_secret))
        .await
        .map_err(ApiError::internal)?;
    let user = match user_id {
        Some(id) => state.storage.find_user(&id).await.map_err(ApiError::internal)?,
        None => None,
    };
    let Some(user) = user else {
        tracing::warn!(target: "audit", "Device sign-in refused: unknown secret");
        return Err(ApiError::unauthorized());
    };
    if state.storage.device_lock(&user.id).await.map_err(ApiError::internal)? {
        let Some(password) = request.password.as_deref() else {
            return Err(ApiError::forbidden_because("Enter your password."));
        };
        require_password(&state, &user.id, password).await?;
    }
    tracing::info!(target: "audit", user_id = %user.id, "Signed in by the device");
    Ok(Json(issue_session(&state, user).await?))
}

/// The key the app gave this process when it started it (V0.11.276).
const PROOF_KEY: &str = "REPOMEMO_LOCAL_PROOF_KEY";
/// The most of a challenge that is answered.
const MAX_CHALLENGE_CHARS: usize = 128;

/// `SHA-256` of `key:challenge`. The app computes the same (`local_server.rs`).
fn proof_of(key: &str, challenge: &str) -> String {
    hex::encode(Sha256::digest(format!("{key}:{challenge}").as_bytes()))
}

#[derive(Deserialize)]
pub(crate) struct ProofQuery {
    challenge: String,
}

#[derive(Serialize)]
pub(crate) struct Proof {
    proof: String,
}

/// `GET /v1/local/proof?challenge=`: shows that this is the server the app started, before the app sends it anything.
/// Another program on the app's port does not know the key, and the answer gives nothing of the key away.
pub(crate) async fn local_proof(headers: HeaderMap, Query(query): Query<ProofQuery>) -> Result<Json<Proof>, ApiError> {
    if !from_the_app(&headers) {
        return Err(ApiError::forbidden_because("Only the app on this computer asks this."));
    }
    if query.challenge.len() > MAX_CHALLENGE_CHARS {
        return Err(ApiError::bad_request("The challenge is too long."));
    }
    let key = std::env::var(PROOF_KEY)
        .ok()
        .filter(|key| !key.is_empty())
        .ok_or_else(|| ApiError::not_found("This server was not started by the app."))?;
    Ok(Json(Proof {
        proof: proof_of(&key, &query.challenge),
    }))
}

/// Refuses anything but the account's own password.
async fn require_password(state: &AppState, user_id: &str, password: &str) -> Result<(), ApiError> {
    let user = state.storage.find_user(user_id).await.map_err(ApiError::internal)?;
    let email = user.and_then(|user| user.email).ok_or_else(ApiError::unauthorized)?;
    let account = state
        .storage
        .find_user_for_auth(&email)
        .await
        .map_err(ApiError::internal)?
        .ok_or_else(ApiError::unauthorized)?;
    if !verify_password(password, &account.password_hash).await? {
        tracing::warn!(target: "audit", user_id = %user_id, "Wrong password for the app's lock");
        return Err(ApiError::forbidden_because("That password is not right."));
    }
    Ok(())
}

#[derive(Serialize)]
pub(crate) struct LockStatus {
    enabled: bool,
}

#[derive(Deserialize)]
pub(crate) struct LockRequest {
    /// The new password; nothing turns the lock off.
    #[serde(default)]
    password: Option<String>,
    /// The password now, asked for while the lock is on.
    #[serde(default)]
    current_password: Option<String>,
}

pub(crate) async fn get_lock(
    SessionSubject(subject): SessionSubject,
    State(state): State<AppState>,
) -> Result<Json<LockStatus>, ApiError> {
    let enabled = state
        .storage
        .device_lock(&subject.user_id)
        .await
        .map_err(ApiError::internal)?;
    Ok(Json(LockStatus { enabled }))
}

/// `PUT /v1/local/lock` (V0.11.254): turns the app's lock on, changes its password, or turns it off.
pub(crate) async fn put_lock(
    SessionSubject(subject): SessionSubject,
    State(state): State<AppState>,
    Json(request): Json<LockRequest>,
) -> Result<Json<LockStatus>, ApiError> {
    let locked = state
        .storage
        .device_lock(&subject.user_id)
        .await
        .map_err(ApiError::internal)?;
    if locked {
        state
            .guards
            .auth
            .check("local-lock", Quota::per_minute(SESSIONS_PER_MINUTE))
            .map_err(|wait| too_many_requests(format!("Too many tries. Try again in {}.", wait_text(wait)), wait))?;
        require_password(
            &state,
            &subject.user_id,
            request.current_password.as_deref().unwrap_or_default(),
        )
        .await?;
    }
    let hash = match request.password.as_deref() {
        Some(password) => {
            validate_password(password, Some(OWNER_EMAIL))?;
            Some(hash_password(password).await?)
        }
        None => None,
    };
    state
        .storage
        .set_device_lock(&subject.user_id, hash.as_deref())
        .await
        .map_err(crate::errors::map_storage_error)?;
    Ok(Json(LockStatus {
        enabled: hash.is_some(),
    }))
}

/// Makes the one account of a personal install when the desktop app has left its secret in `file`, then removes the
/// file. Later, a file means the app has a new secret (the credential store was cleared): the owner signs in with that
/// one from then on, and no account is made. Answers whether an account was made.
pub(crate) async fn bootstrap_owner(storage: &StorageEngine, file: &Path) -> Result<bool> {
    let secret = match std::fs::read_to_string(file) {
        Ok(secret) => secret,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(false),
        Err(error) => return Err(error).context("The bootstrap file could not be read"),
    };
    if secret.trim().len() < MIN_SECRET_CHARS {
        bail!("The bootstrap file must hold at least {MIN_SECRET_CHARS} characters.");
    }
    // Nobody types this password: the owner signs in with the device secret, and may set a lock later.
    let password_hash = crate::auth::hash_password(&random_secret())
        .await
        .map_err(|_| anyhow::anyhow!("The owner's password could not be made."))?;
    let owner = storage.create_setup_admin(OWNER_EMAIL, "Owner", &password_hash).await?;
    if let Some(owner) = &owner {
        storage.complete_setup(Some(&owner.id)).await?;
        storage.set_device_secret(&owner.id, &hash_secret(&secret)).await?;
        storage
            .record_system_event(
                Some(&owner.id),
                "server_setup_admin_created",
                "Made the owner of this personal install.",
            )
            .await?;
    } else if let Some(existing) = storage.find_user_by_email(OWNER_EMAIL).await? {
        // Only somebody who can write in the owner's folder can leave this file, and they can read the database already.
        storage.set_device_secret(&existing.id, &hash_secret(&secret)).await?;
        storage
            .record_system_event(
                Some(&existing.id),
                "device_secret_replaced",
                "The app on this computer has a new secret to sign in with.",
            )
            .await?;
    }
    std::fs::remove_file(file).context("The bootstrap file could not be removed")?;
    Ok(owner.is_some())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_this_computer_is_listened_to() {
        assert!(check_address("127.0.0.1:49152".parse().unwrap()).is_ok());
        for address in ["0.0.0.0:3020", "192.168.1.20:3020", "[::]:3020", "[::1]:3020"] {
            assert!(check_address(address.parse().unwrap()).is_err(), "{address}");
        }
    }

    #[test]
    fn a_restored_folder_takes_the_place_of_the_data_which_is_kept() {
        let home = std::env::temp_dir().join(format!("repomemo-swap-{}", uuid::Uuid::new_v4()));
        let (data, restored) = (home.join("data"), home.join("data.restored"));
        std::fs::create_dir_all(&data).unwrap();
        std::fs::create_dir_all(&restored).unwrap();
        std::fs::write(data.join("which"), "old").unwrap();
        std::fs::write(restored.join("which"), "from the backup").unwrap();

        let aside = swap_in(&data, &restored, "20261210-000000").unwrap().unwrap();
        assert_eq!(std::fs::read_to_string(data.join("which")).unwrap(), "from the backup");
        assert_eq!(std::fs::read_to_string(aside.join("which")).unwrap(), "old");

        // Nothing to put in place: the data stays where it is.
        assert!(swap_in(&data, &home.join("absent"), "20261210-000001").is_err());
        assert!(data.join("which").is_file());
        let _ = std::fs::remove_dir_all(home);
    }

    #[test]
    fn the_model_servers_of_this_computer_are_allowed_by_name() {
        let hosts = default_ai_hosts();
        for host in ["127.0.0.1:11434", "127.0.0.1:1234", "127.0.0.1:8080"] {
            assert!(hosts.iter().any(|allowed| allowed == host), "{host}");
        }
        assert!(!hosts.iter().any(|allowed| allowed.contains('*')));
    }

    #[test]
    fn the_arguments_the_app_passes_become_settings() {
        let arguments: Vec<String> = [
            "--profile",
            "personal",
            "--bind",
            "127.0.0.1:5000",
            "--data",
            "C:\\data",
        ]
        .map(str::to_owned)
        .to_vec();
        assert_eq!(
            parse_arguments(&arguments).unwrap(),
            vec![
                ("REPOMEMO_PROFILE", "personal".to_owned()),
                ("REPOMEMO_SERVER_ADDR", "127.0.0.1:5000".to_owned()),
                ("REPOMEMO_SERVER_DATA_DIR", "C:\\data".to_owned()),
            ]
        );
        assert!(parse_arguments(&["--bind".to_owned()]).is_err());
        assert!(parse_arguments(&["--health".to_owned()]).unwrap().is_empty());
    }

    /// The same value the app's own test expects.
    #[test]
    fn the_proof_is_the_one_the_app_computes() {
        assert_eq!(
            proof_of("key", "challenge"),
            "f910ecf0c0d13cb9ba331f45b38383490b2452ec6461522e9d18e6f09d022fd2"
        );
    }

    #[test]
    fn only_the_apps_own_pages_may_ask() {
        let with = |origin: &str| {
            let mut headers = HeaderMap::new();
            headers.insert(header::ORIGIN, origin.parse().unwrap());
            headers
        };
        assert!(from_the_app(&HeaderMap::new()), "the shell sends no origin");
        assert!(from_the_app(&with("http://tauri.localhost")));
        assert!(from_the_app(&with("tauri://localhost")));
        for foreign in [
            "https://example.com",
            "http://127.0.0.1:3000",
            "http://localhost",
            "null",
            "http://tauri.localhost.example.com",
        ] {
            assert!(!from_the_app(&with(foreign)), "{foreign}");
        }
    }

    /// The file makes the owner once; a second file makes nobody, and both are removed.
    #[tokio::test]
    async fn the_bootstrap_works_once() {
        let folder = std::env::temp_dir().join(format!("repomemo-bootstrap-{}", uuid::Uuid::new_v4()));
        let core = repomemo_api::RepoMemoCore::boot(folder.join("data")).await.unwrap();
        let file = folder.join("bootstrap");

        let first = random_secret();
        std::fs::write(&file, &first).unwrap();
        assert!(bootstrap_owner(core.storage(), &file).await.unwrap());
        assert!(!file.exists(), "the file is removed");
        assert_eq!(core.storage().system_admin_count().await.unwrap(), 1);
        let owner = core.storage().device_secret_user(&hash_secret(&first)).await.unwrap();
        assert!(owner.is_some(), "the secret signs the owner in");

        let second = random_secret();
        std::fs::write(&file, &second).unwrap();
        assert!(!bootstrap_owner(core.storage(), &file).await.unwrap());
        assert!(!file.exists());
        assert_eq!(core.storage().count_users().await.unwrap(), 1);
        let again = core.storage().device_secret_user(&hash_secret(&second)).await.unwrap();
        assert_eq!(again, owner, "the new secret is the owner's");
        let old = core.storage().device_secret_user(&hash_secret(&first)).await.unwrap();
        assert!(old.is_none(), "and the old one no longer signs in");

        assert!(
            !bootstrap_owner(core.storage(), &file).await.unwrap(),
            "no file, nothing to do"
        );
        drop(core);
        let _ = std::fs::remove_dir_all(folder);
    }
}
