//! First-run onboarding of a new server.
//!
//! A brand-new server (no account yet) shows an onboarding in the web app
//! instead of sign-in. It creates the first system administrator, checks the
//! server, takes the first settings and is then completed, after which it
//! never shows again. Guardrails:
//! - creating the first administrator needs a **one-time setup code** printed
//!   on the server console at startup (or set with `REPOMEMO_SETUP_CODE`), so
//!   whoever reaches a freshly exposed server first cannot claim it; failed
//!   codes are counted per address and locked out like failed sign-ins;
//! - the administrator can only be created while no account exists, in one
//!   transaction, so two requests cannot both succeed;
//! - public registration is refused until the onboarding is complete;
//! - the remaining steps need the new system administrator's session;
//! - completion is permanent: every setup endpoint refuses afterwards, and a
//!   server that already has accounts is complete from the start.
//!
//! `REPOMEMO_SETUP_WIZARD=false` turns the onboarding off for scripted
//! installs; the first account to register then becomes system administrator.

use std::{path::PathBuf, time::Duration};

use axum::{extract::State, http::StatusCode, Json};
use rand_core::{OsRng, RngCore};
use repomemo_storage::SetupState;
use serde::{Deserialize, Serialize};

use crate::{
    check_auth_quota,
    conversion::ConverterStatus,
    hash_password, issue_session, logs, map_storage_error,
    security::{too_many_requests, wait_text},
    validate_registration, ApiError, AppState, AuthAction, AuthenticatedSubject, ClientIp, RegisterRequest,
    TokenResponse,
};

/// Failed setup codes from one address before it must wait.
const MAX_CODE_FAILURES: u32 = 10;
const CODE_LOCKOUT: Duration = Duration::from_secs(15 * 60);
/// Letters and digits that cannot be mistaken for one another.
const CODE_ALPHABET: &[u8] = b"ABCDEFGHJKLMNPQRSTUVWXYZ23456789";

/// What the onboarding needs at run time, fixed at startup.
pub(crate) struct SetupGate {
    /// The onboarding is on (`REPOMEMO_SETUP_WIZARD`, default true).
    pub wizard: bool,
    /// The one-time code, normalised; only while the server is new.
    code: Option<String>,
    facts: SetupFacts,
}

/// Facts about the configuration the server checks report on.
pub(crate) struct SetupFacts {
    pub secret_key_from_env: bool,
    pub allowed_origins: Vec<String>,
    pub repo_roots: Vec<String>,
    /// The hosts remote repository links may use; empty means they are off.
    pub git_hosts: Vec<String>,
    pub ai_hosts_restricted: bool,
    pub trust_proxy: bool,
    pub public_url: Option<String>,
    pub data_dir: PathBuf,
}

impl SetupGate {
    /// Prepares the onboarding. On a new server with the onboarding on, this
    /// takes the code from the configuration or makes one, and prints it on
    /// the console (not into the log files).
    pub(crate) fn prepare(wizard: bool, configured_code: Option<&str>, state: &SetupState, facts: SetupFacts) -> Self {
        let code = (wizard && *state == SetupState::New).then(|| match configured_code {
            Some(code) => {
                tracing::warn!(target: "audit", "This server is not set up yet: open the web app and enter the setup code from REPOMEMO_SETUP_CODE");
                normalise_code(code)
            }
            None => {
                let code = generate_code();
                eprintln!(
                    "\n================================================================\n  RepoMemo is not set up yet.\n  Open the web app and enter this one-time setup code:\n\n      {}\n\n  It changes every time the server starts until setup is done.\n================================================================\n",
                    display_code(&code)
                );
                tracing::warn!(target: "audit", "This server is not set up yet: open the web app and enter the setup code printed on the console");
                code
            }
        });
        if wizard && matches!(state, SetupState::Finishing { .. }) {
            tracing::warn!("Server setup is not finished: sign in as the system administrator to complete it");
        }
        Self { wizard, code, facts }
    }

    fn code_matches(&self, candidate: &str) -> bool {
        self.code
            .as_deref()
            .is_some_and(|expected| codes_match(expected, candidate))
    }
}

/// Whether `candidate` is the normalised `expected` code, ignoring case and
/// separators.
pub(crate) fn codes_match(expected: &str, candidate: &str) -> bool {
    let candidate = normalise_code(candidate);
    // Compare every byte so the time taken does not reveal how much matched.
    expected.len() == candidate.len()
        && expected
            .bytes()
            .zip(candidate.bytes())
            .fold(0_u8, |difference, (left, right)| difference | (left ^ right))
            == 0
}

pub(crate) fn generate_code() -> String {
    let mut bytes = [0_u8; 12];
    OsRng.fill_bytes(&mut bytes);
    bytes
        .iter()
        .map(|byte| CODE_ALPHABET[usize::from(*byte) % CODE_ALPHABET.len()] as char)
        .collect()
}

/// Upper case without separators, so `abcd-efgh` and `ABCDEFGH` match.
pub(crate) fn normalise_code(code: &str) -> String {
    code.chars()
        .filter(|character| character.is_ascii_alphanumeric())
        .map(|character| character.to_ascii_uppercase())
        .collect()
}

pub(crate) fn display_code(code: &str) -> String {
    code.as_bytes()
        .chunks(4)
        .map(|chunk| String::from_utf8_lossy(chunk).into_owned())
        .collect::<Vec<_>>()
        .join("-")
}

/// Whether the onboarding is still to be done (it is on and not complete).
pub(crate) async fn setup_pending(state: &AppState) -> Result<bool, ApiError> {
    if !state.setup.wizard {
        return Ok(false);
    }
    Ok(!state
        .storage
        .setup_state()
        .await
        .map_err(map_storage_error)?
        .is_complete())
}

#[derive(Debug, Serialize)]
pub(crate) struct SetupStatus {
    /// `new`, `finishing` or `complete`.
    state: &'static str,
    /// The web app should show the onboarding.
    onboarding: bool,
}

async fn status(state: &AppState) -> Result<SetupStatus, ApiError> {
    let current = state.storage.setup_state().await.map_err(map_storage_error)?;
    Ok(SetupStatus {
        state: match current {
            SetupState::New => "new",
            SetupState::Finishing { .. } => "finishing",
            SetupState::Complete => "complete",
        },
        onboarding: state.setup.wizard && !current.is_complete(),
    })
}

/// Public: whether this server still has to be set up.
pub(crate) async fn get_status(State(state): State<AppState>) -> Result<Json<SetupStatus>, ApiError> {
    status(&state).await.map(Json)
}

#[derive(Debug, Deserialize)]
pub(crate) struct VerifyCodeRequest {
    code: String,
}

/// Refuses unless the server is new, the onboarding is on and the code is
/// right. Failures count towards a lockout of the caller's address.
async fn check_new_server_and_code(state: &AppState, client: &ClientIp, code: &str) -> Result<(), ApiError> {
    if !state.setup.wizard {
        return Err(ApiError::not_found("The onboarding is turned off on this server."));
    }
    if state.storage.setup_state().await.map_err(map_storage_error)? != SetupState::New {
        return Err(ApiError::conflict("This server already has its system administrator."));
    }
    let key = format!("setup:{}", client.limit_key());
    if let Some(wait) = state.guards.logins.locked_for(&key) {
        return Err(too_many_requests(
            format!(
                "Too many wrong setup codes from this address. Try again in {}.",
                wait_text(wait)
            ),
            wait,
        ));
    }
    if !state.setup.code_matches(code) {
        let locked = state
            .guards
            .logins
            .record_failure(&key, MAX_CODE_FAILURES, CODE_LOCKOUT);
        tracing::warn!(target: "audit", client = %client.0, locked, "Wrong server setup code");
        return Err(ApiError::forbidden_because(
            "The setup code is not correct. It is printed on the server console when the server starts.",
        ));
    }
    state.guards.logins.clear(&key);
    Ok(())
}

/// Public, new server only: checks the setup code before the account form.
pub(crate) async fn verify_code(
    State(state): State<AppState>,
    client: ClientIp,
    Json(request): Json<VerifyCodeRequest>,
) -> Result<StatusCode, ApiError> {
    check_auth_quota(&state, &client, AuthAction::SignIn)?;
    check_new_server_and_code(&state, &client, &request.code).await?;
    Ok(StatusCode::NO_CONTENT)
}

#[derive(Debug, Deserialize)]
pub(crate) struct CreateAdminRequest {
    code: String,
    email: String,
    display_name: String,
    password: String,
}

/// Public, new server only: creates the first system administrator and signs
/// them in.
pub(crate) async fn create_admin(
    State(state): State<AppState>,
    client: ClientIp,
    Json(request): Json<CreateAdminRequest>,
) -> Result<(StatusCode, Json<TokenResponse>), ApiError> {
    check_auth_quota(&state, &client, AuthAction::SignIn)?;
    check_new_server_and_code(&state, &client, &request.code).await?;
    validate_registration(&RegisterRequest {
        email: request.email.clone(),
        display_name: request.display_name.clone(),
        password: request.password.clone(),
        invitation_token: None,
    })?;
    let password_hash = hash_password(&request.password).await?;
    let user = state
        .storage
        .create_setup_admin(&request.email, &request.display_name, &password_hash)
        .await
        .map_err(map_storage_error)?
        .ok_or_else(|| ApiError::conflict("This server already has its system administrator."))?;
    state
        .storage
        .touch_user_connection(&user.id)
        .await
        .map_err(ApiError::internal)?;
    let detail = format!(
        "{} was created as the first system administrator during server setup.",
        user.email.as_deref().unwrap_or("An account")
    );
    tracing::info!(target: "audit", user_id = %user.id, client = %client.0, "{detail}");
    if let Err(error) = state
        .storage
        .record_system_event(Some(&user.id), "server_setup_admin_created", &detail)
        .await
    {
        tracing::error!(error = %error, "Failed to record a system audit event");
    }
    let session = issue_session(&state, user).await?;
    Ok((StatusCode::CREATED, Json(session)))
}

/// The remaining steps belong to the system administrator, while the server
/// is still being set up.
async fn require_finishing_admin(state: &AppState, subject: &AuthenticatedSubject) -> Result<(), ApiError> {
    if !state.setup.wizard {
        return Err(ApiError::not_found("The onboarding is turned off on this server."));
    }
    if !subject.is_system_admin {
        return Err(ApiError::forbidden_because(
            "Only the system administrator can finish setting up the server.",
        ));
    }
    match state.storage.setup_state().await.map_err(map_storage_error)? {
        SetupState::Finishing { .. } => Ok(()),
        SetupState::Complete => Err(ApiError::conflict("This server is already set up.")),
        SetupState::New => Err(ApiError::conflict("Create the system administrator first.")),
    }
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "snake_case")]
enum CheckStatus {
    Ok,
    Info,
    Warning,
    Error,
}

#[derive(Debug, Serialize)]
pub(crate) struct SetupCheck {
    key: &'static str,
    label: &'static str,
    status: CheckStatus,
    detail: String,
    /// What to do about a warning or an error.
    advice: Option<&'static str>,
}

/// Checks the server's environment for the onboarding.
pub(crate) async fn checks(
    subject: AuthenticatedSubject,
    State(state): State<AppState>,
) -> Result<Json<Vec<SetupCheck>>, ApiError> {
    require_finishing_admin(&state, &subject).await?;
    let facts = &state.setup.facts;
    let mut checks = Vec::new();

    checks.push(match state.storage.ping().await {
        Ok(()) => SetupCheck {
            key: "database",
            label: "Database",
            status: CheckStatus::Ok,
            detail: "The database answers.".to_owned(),
            advice: None,
        },
        Err(error) => SetupCheck {
            key: "database",
            label: "Database",
            status: CheckStatus::Error,
            detail: format!("The database does not answer: {error}"),
            advice: Some("Check that the data folder is on a local disk with free space."),
        },
    });

    let probe = facts.data_dir.join(format!(".setup-check-{}", uuid_like()));
    let writable = tokio::fs::write(&probe, b"ok").await.is_ok() && tokio::fs::remove_file(&probe).await.is_ok();
    checks.push(SetupCheck {
        key: "data_folder",
        label: "Data folder",
        status: if writable { CheckStatus::Ok } else { CheckStatus::Error },
        detail: format!(
            "{} {}",
            facts.data_dir.display(),
            if writable { "is writable." } else { "cannot be written." }
        ),
        advice: (!writable)
            .then_some("Give the server's account write access to its data folder (REPOMEMO_SERVER_DATA_DIR)."),
    });

    checks.push(if facts.secret_key_from_env {
        SetupCheck { key: "secret_key", label: "Key for stored credentials", status: CheckStatus::Ok, detail: "AI provider keys are encrypted with REPOMEMO_SECRET_KEY.".to_owned(), advice: None }
    } else {
        SetupCheck { key: "secret_key", label: "Key for stored credentials", status: CheckStatus::Warning, detail: "AI provider keys are encrypted with the key file secret.key in the data folder.".to_owned(), advice: Some("Back up secret.key together with the database, or set REPOMEMO_SECRET_KEY from a secret store so a copy of the data folder alone reveals nothing.") }
    });

    let git = tokio::time::timeout(
        Duration::from_secs(5),
        tokio::process::Command::new("git")
            .arg("--version")
            .kill_on_drop(true)
            .output(),
    )
    .await;
    checks.push(match git {
        Ok(Ok(output)) if output.status.success() => SetupCheck {
            key: "git",
            label: "git",
            status: CheckStatus::Ok,
            detail: String::from_utf8_lossy(&output.stdout).trim().to_owned(),
            advice: None,
        },
        _ => SetupCheck {
            key: "git",
            label: "git",
            status: CheckStatus::Warning,
            detail: "git was not found.".to_owned(),
            advice: Some("Install git and add it to the server's PATH to link repositories."),
        },
    });

    checks.push(match state.converter.status() {
        ConverterStatus::Ready => {
            let sandboxed = state.converter.sandboxed();
            SetupCheck {
                key: "libreoffice",
                label: "LibreOffice",
                status: if sandboxed { CheckStatus::Ok } else { CheckStatus::Info },
                detail: if sandboxed { "Word, Excel and PowerPoint files get layout-accurate previews, converted inside the sandbox command.".to_owned() } else { "Word, Excel and PowerPoint files get layout-accurate previews. LibreOffice reads uploaded files on this machine without a sandbox.".to_owned() },
                advice: (!sandboxed).then_some("Set REPOMEMO_SOFFICE_WRAPPER to a command that runs it without network and without the data folder (see the operations notes)."),
            }
        }
        ConverterStatus::Refused(problem) => SetupCheck {
            key: "libreoffice",
            label: "LibreOffice",
            status: CheckStatus::Warning,
            detail: format!("Office previews are turned on, but this LibreOffice is refused: {problem}. Office files show extracted text and tables."),
            advice: Some("Install LibreOffice 26.2.5 or later (26.8.0 or later on the next line), or turn REPOMEMO_OFFICE_PREVIEWS off."),
        },
        ConverterStatus::Checking => SetupCheck {
            key: "libreoffice",
            label: "LibreOffice",
            status: CheckStatus::Info,
            detail: "Office previews are turned on; the release LibreOffice reports is being checked.".to_owned(),
            advice: None,
        },
        ConverterStatus::Off => SetupCheck {
            key: "libreoffice",
            label: "LibreOffice",
            status: CheckStatus::Info,
            detail: "Installed, but layout-accurate previews are off: Office files show extracted text and tables.".to_owned(),
            advice: Some("Optional. Set REPOMEMO_OFFICE_PREVIEWS=true to turn them on (LibreOffice 26.2.5 or later, with REPOMEMO_SOFFICE_WRAPPER as a sandbox)."),
        },
        ConverterStatus::NotInstalled if state.converter.requested() => SetupCheck {
            key: "libreoffice",
            label: "LibreOffice",
            status: CheckStatus::Warning,
            detail: "Office previews are turned on, but LibreOffice was not found: Office files show extracted text and tables.".to_owned(),
            advice: Some("Install LibreOffice 26.2.5 or later, or set REPOMEMO_SOFFICE to its soffice program."),
        },
        ConverterStatus::NotInstalled => SetupCheck { key: "libreoffice", label: "LibreOffice", status: CheckStatus::Info, detail: "Not installed: Office files show extracted text and tables.".to_owned(), advice: Some("Optional. Install LibreOffice 26.2.5 or later and set REPOMEMO_OFFICE_PREVIEWS=true for faithful previews.") },
    });

    checks.push(match state.core.text_recognizer() {
        Some(recognizer) => SetupCheck {
            key: "tesseract",
            label: "Text recognition",
            status: CheckStatus::Ok,
            detail: format!(
                "Scans are read with Tesseract, in {}.",
                recognizer.languages().join(", ")
            ),
            advice: None,
        },
        None => SetupCheck {
            key: "tesseract",
            label: "Text recognition",
            status: CheckStatus::Info,
            detail: "Off: the pages of a scan are kept without their text, unless a vision model reads them."
                .to_owned(),
            advice: Some(
                "Optional. Install Tesseract with the languages of your documents and set REPOMEMO_TESSERACT=auto.",
            ),
        },
    });

    checks.push(SetupCheck {
        key: "origins",
        label: "Browser origins",
        status: if facts.allowed_origins.is_empty() {
            CheckStatus::Warning
        } else {
            CheckStatus::Ok
        },
        detail: if facts.allowed_origins.is_empty() {
            "No browser origin is allowed.".to_owned()
        } else {
            facts.allowed_origins.join(", ")
        },
        advice: facts
            .allowed_origins
            .is_empty()
            .then_some("Set REPOMEMO_ALLOWED_ORIGIN to the address people open, and serve it over HTTPS."),
    });

    checks.push(if facts.repo_roots.is_empty() {
        SetupCheck {
            key: "repo_roots",
            label: "Repository folders",
            status: CheckStatus::Info,
            detail: "Repository links are turned off.".to_owned(),
            advice: Some("Optional. Set REPOMEMO_REPO_ROOTS to the folders that hold repositories to link them."),
        }
    } else {
        SetupCheck {
            key: "repo_roots",
            label: "Repository folders",
            status: CheckStatus::Ok,
            detail: facts.repo_roots.join(", "),
            advice: None,
        }
    });

    checks.push(if facts.git_hosts.is_empty() {
        SetupCheck {
            key: "git_hosts",
            label: "Remote repository hosts",
            status: CheckStatus::Info,
            detail: "Links to remote repositories are turned off.".to_owned(),
            advice: Some("Optional. Set REPOMEMO_GIT_ALLOWED_HOSTS to the hosts repositories may be fetched from, such as github.com."),
        }
    } else {
        SetupCheck {
            key: "git_hosts",
            label: "Remote repository hosts",
            status: CheckStatus::Ok,
            detail: facts.git_hosts.join(", "),
            advice: None,
        }
    });

    checks.push(SetupCheck {
        key: "ai_hosts",
        label: "AI provider addresses",
        status: if facts.ai_hosts_restricted {
            CheckStatus::Ok
        } else {
            CheckStatus::Info
        },
        detail: if facts.ai_hosts_restricted {
            "This machine's Ollama (port 11434) and the cloud providers RepoMemo knows by name, unless REPOMEMO_AI_ALLOWED_HOSTS lists others."
                .to_owned()
        } else {
            "Any address except link-local and cloud-metadata ones (REPOMEMO_AI_ALLOWED_HOSTS=*).".to_owned()
        },
        advice: (!facts.ai_hosts_restricted)
            .then_some("Set REPOMEMO_AI_ALLOWED_HOSTS to the AI services you use instead of *."),
    });

    // Over HTTPS the server is almost always behind a proxy, and then every
    // client would share the proxy's address for limits and lockouts.
    let https = facts
        .public_url
        .as_deref()
        .is_some_and(|url| url.starts_with("https://"));
    checks.push(SetupCheck {
        key: "public_url",
        label: "Public address",
        status: if https { CheckStatus::Ok } else { CheckStatus::Warning },
        detail: match facts.public_url.as_deref() {
            Some(url) if https => format!("{url}: HSTS is on and the refresh cookie is Secure."),
            Some(url) => format!("{url} is not HTTPS: HSTS is off and the refresh cookie is not Secure."),
            None => "Not set: HSTS is off and the refresh cookie is not Secure.".to_owned(),
        },
        advice: (!https).then_some("Serve RepoMemo over HTTPS behind a reverse proxy and set REPOMEMO_PUBLIC_URL=https://… (see the production guide)."),
    });

    checks.push(SetupCheck {
        key: "proxy",
        label: "Client addresses",
        status: if facts.trust_proxy || !https {
            CheckStatus::Ok
        } else {
            CheckStatus::Warning
        },
        detail: if facts.trust_proxy {
            "Taken from X-Forwarded-For (behind a trusted proxy).".to_owned()
        } else {
            "Taken from the connection.".to_owned()
        },
        advice: (https && !facts.trust_proxy).then_some(
            "Behind a reverse proxy, set REPOMEMO_TRUST_PROXY=true so sign-in limits apply per person, not per proxy.",
        ),
    });

    let mail_ready = state.mail.is_ready().await;
    checks.push(SetupCheck {
        key: "mail",
        label: "Outgoing mail",
        status: if mail_ready { CheckStatus::Ok } else { CheckStatus::Info },
        detail: if mail_ready {
            "A mail server is saved and sending is on.".to_owned()
        } else {
            "Not set up: invitations and reset links are passed on by hand.".to_owned()
        },
        advice: (!mail_ready)
            .then_some("Optional. Set up the mail server in System › Settings › Mail, then send a test message."),
    });

    let backup_hours = state.settings().backup_interval_hours;
    checks.push(SetupCheck {
        key: "backups",
        label: "Automatic backups",
        status: if backup_hours > 0 {
            CheckStatus::Ok
        } else {
            CheckStatus::Warning
        },
        detail: if backup_hours > 0 {
            format!("A backup is made when the newest is older than {backup_hours} hours.")
        } else {
            "Off: backups are made by hand only.".to_owned()
        },
        advice: (backup_hours == 0).then_some(
            "Set REPOMEMO_BACKUP_INTERVAL_HOURS (24 is a good start) and copy the backups folder to another machine.",
        ),
    });

    let copy_dir = state
        .backup_copy_dir
        .as_ref()
        .map(|folder| folder.display().to_string());
    checks.push(SetupCheck {
        key: "backup_copy",
        label: "Second copy of backups",
        status: if copy_dir.is_some() { CheckStatus::Ok } else { CheckStatus::Info },
        detail: match &copy_dir {
            Some(folder) => format!("Each backup is copied to {folder} and checked there."),
            None => "Off: backups stay on the disk that holds the data.".to_owned(),
        },
        advice: copy_dir.is_none().then_some(
            "Recommended: set REPOMEMO_BACKUP_COPY_DIR to a folder on another disk or a mounted share, so a lost disk does not take the backups with it.",
        ),
    });

    let sealed = state.backup_key.is_some();
    checks.push(SetupCheck {
        key: "backup_encryption",
        label: "Backup encryption",
        status: if sealed { CheckStatus::Ok } else { CheckStatus::Info },
        detail: if sealed {
            "Backups are sealed with REPOMEMO_BACKUP_KEY. Keep that key somewhere other than the backups: without it they cannot be restored.".to_owned()
        } else {
            "Off: backups are copies of the data folder, including the key to the saved secrets.".to_owned()
        },
        advice: (!sealed).then_some(
            "Recommended when backups leave this machine: set REPOMEMO_BACKUP_KEY (16 or more characters) and store it apart from the backups.",
        ),
    });

    // Only when an operator set a folder of templates: without one there is nothing to check.
    let template_files = state.template_files();
    if let Some(folder) = &template_files.folder {
        let left_out = template_files.problems.len();
        checks.push(SetupCheck {
            key: "template_files",
            label: "Template files",
            status: if left_out == 0 { CheckStatus::Ok } else { CheckStatus::Warning },
            detail: format!(
                "{} added from {folder}{}.",
                template_files.loaded.len(),
                if left_out == 0 {
                    String::new()
                } else {
                    format!(", {left_out} left out: {}", template_files.problems.iter().map(|problem| problem.file.as_str()).collect::<Vec<_>>().join(", "))
                }
            ),
            advice: (left_out > 0).then_some(
                "System › Overview says what is wrong with each file. A file that is left out never stops the server; it is read again once you correct it.",
            ),
        });
    }

    checks.push(SetupCheck {
        key: "log_files",
        label: "Log files",
        status: if logs::writing_files() {
            CheckStatus::Ok
        } else {
            CheckStatus::Info
        },
        detail: if logs::writing_files() {
            "Daily log files are written to the data folder.".to_owned()
        } else {
            "Logs go to the console only.".to_owned()
        },
        advice: None,
    });

    Ok(Json(checks))
}

fn uuid_like() -> String {
    let mut bytes = [0_u8; 8];
    OsRng.fill_bytes(&mut bytes);
    bytes.iter().map(|byte| format!("{byte:02x}")).collect()
}

/// Completes the onboarding for good.
pub(crate) async fn complete(
    subject: AuthenticatedSubject,
    State(state): State<AppState>,
) -> Result<Json<SetupStatus>, ApiError> {
    require_finishing_admin(&state, &subject).await?;
    if !state
        .storage
        .complete_setup(Some(&subject.user_id))
        .await
        .map_err(map_storage_error)?
    {
        return Err(ApiError::conflict("This server is already set up."));
    }
    tracing::info!(target: "audit", user_id = %subject.user_id, "Server setup completed");
    if let Err(error) = state
        .storage
        .record_system_event(
            Some(&subject.user_id),
            "server_setup_completed",
            "Completed the server setup.",
        )
        .await
    {
        tracing::error!(error = %error, "Failed to record a system audit event");
    }
    status(&state).await.map(Json)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn codes_are_unambiguous_and_compared_without_separators() {
        let code = generate_code();
        assert_eq!(code.len(), 12);
        assert!(code.bytes().all(|byte| CODE_ALPHABET.contains(&byte)));
        let gate = SetupGate {
            wizard: true,
            code: Some(code.clone()),
            facts: SetupFacts {
                secret_key_from_env: false,
                allowed_origins: Vec::new(),
                repo_roots: Vec::new(),
                git_hosts: Vec::new(),
                ai_hosts_restricted: false,
                trust_proxy: false,
                public_url: None,
                data_dir: PathBuf::new(),
            },
        };
        assert!(gate.code_matches(&display_code(&code).to_lowercase()));
        assert!(gate.code_matches(&format!(" {code} ")));
        assert!(!gate.code_matches(&code[..11]));
        assert!(!gate.code_matches(""));
        let closed = SetupGate { code: None, ..gate };
        assert!(
            !closed.code_matches(&code),
            "no code once the server has an administrator"
        );
    }
}
