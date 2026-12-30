//! The admin console: typed commands for technical administrators.
//!
//! `POST /v1/system/console` takes one line such as `jobs list --status failed`
//! and runs it through the same handler the System pages call, so rights,
//! validation and audit records stay the same. The console only parses, calls
//! the handler and picks how the answer is best shown. Commands that change
//! something are dry runs unless the line carries `--yes`; when they run, a
//! `console_command` audit event records the exact line.
//!
//! Design: `mindmap/technical/admin-console.md`.

use std::collections::BTreeMap;

use axum::{
    extract::{Path, Query, State},
    Json,
};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

use super::{
    apply_setting, audit, read_setting, require_system_admin, spec, JobsQuery, LogsQuery, MaintenanceStatus,
    SettingKind, UpdateSettingsRequest,
};
use crate::{
    logs::CATEGORIES, map_storage_error, ApiError, AppState, AuthenticatedSubject, ReadingSubject, SessionSubject,
};

mod models;
mod operations;
mod people;
mod upkeep;
mod workspaces;

/// Longer lines are refused before they are parsed.
const MAX_COMMAND_LENGTH: usize = 2_000;

const LOG_LEVELS: &[&str] = &["error", "warn", "info", "debug", "trace"];

/// One command of the catalog.
#[derive(Debug, Serialize)]
pub(crate) struct CommandSpec {
    name: &'static str,
    usage: &'static str,
    summary: &'static str,
    /// Changes something: a dry run unless `--yes` is given.
    changes: bool,
    /// Words that must follow the name.
    #[serde(skip)]
    arguments: usize,
    /// The `--flag value` options it accepts (`--yes` is accepted everywhere).
    #[serde(skip)]
    flags: &'static [&'static str],
}

const COMMANDS: &[CommandSpec] = &[
    CommandSpec { name: "help", usage: "help [command]", summary: "Lists the commands, or the ones starting with a word.", changes: false, arguments: 0, flags: &[] },
    CommandSpec { name: "status", usage: "status", summary: "Version, uptime, storage, background work and traffic.", changes: false, arguments: 0, flags: &[] },
    CommandSpec { name: "jobs list", usage: "jobs list [--status pending|running|completed|failed|cancelled] [--limit n]", summary: "Jobs across every workspace, newest first.", changes: false, arguments: 0, flags: &["status", "limit"] },
    CommandSpec { name: "jobs cancel", usage: "jobs cancel <job-id> --yes", summary: "Asks a pending or running job to stop at its next step.", changes: true, arguments: 1, flags: &[] },
    CommandSpec { name: "jobs pause", usage: "jobs pause indexing|embeddings|syncs|all --yes", summary: "Lets no new work of a kind begin; what runs is finished (system administrators).", changes: true, arguments: 1, flags: &[] },
    CommandSpec { name: "jobs resume", usage: "jobs resume indexing|embeddings|syncs|all --yes", summary: "Lets paused work go on (system administrators).", changes: true, arguments: 1, flags: &[] },
    CommandSpec { name: "jobs drain", usage: "jobs drain --yes", summary: "Pauses every kind of work and waits up to 20 seconds for what runs, before a stop or an upgrade (system administrators).", changes: true, arguments: 0, flags: &[] },
    CommandSpec { name: "jobs retry", usage: "jobs retry indexing|embedding|repo_sync|connector_sync|all --yes", summary: "Runs the failed jobs of a kind again, each once, newest first (at most 200).", changes: true, arguments: 1, flags: &[] },
    CommandSpec { name: "settings list", usage: "settings list", summary: "Run-time settings with their value and server default.", changes: false, arguments: 0, flags: &[] },
    CommandSpec { name: "settings set", usage: "settings set <key> <value> --yes", summary: "Changes a run-time setting.", changes: true, arguments: 2, flags: &[] },
    CommandSpec { name: "settings reset", usage: "settings reset <key> --yes", summary: "Restores a setting's server default.", changes: true, arguments: 1, flags: &[] },
    CommandSpec { name: "logs", usage: "logs [--level warn] [--category security|activity|jobs|http|ai|database|performance|server] [--grep text] [--workspace id] [--day YYYY-MM-DD] [--limit n] [--after sequence] [--follow]", summary: "Log events, newest first: recent ones, or a day's file.", changes: false, arguments: 0, flags: &["level", "category", "grep", "workspace", "day", "limit", "after"] },
    CommandSpec { name: "users list", usage: "users list", summary: "Every account with its roles and sessions.", changes: false, arguments: 0, flags: &[] },
    CommandSpec { name: "users cairn-admin", usage: "users cairn-admin <email> on|off --yes", summary: "Makes an account a CAIRN administrator, or removes the role (system administrators). System administrators are CAIRN administrators by right.", changes: true, arguments: 2, flags: &[] },
    CommandSpec { name: "users reset-link", usage: "users reset-link <email> --yes", summary: "Creates a one-time link, valid for 24 hours, that lets the account choose a new password.", changes: true, arguments: 1, flags: &[] },
    CommandSpec { name: "tokens list", usage: "tokens list [--user email]", summary: "Personal access tokens of your account, or of another account (system administrators).", changes: false, arguments: 0, flags: &["user"] },
    CommandSpec { name: "users unlock", usage: "users unlock <email> --yes", summary: "Lifts the sign-in lockouts of an account.", changes: true, arguments: 1, flags: &[] },
    CommandSpec { name: "users signout", usage: "users signout <email> --yes", summary: "Signs an account out of every device.", changes: true, arguments: 1, flags: &[] },
    CommandSpec { name: "users deactivate", usage: "users deactivate <email> --yes", summary: "Deactivates an account: it cannot sign in or use a token, its sessions, tokens and sent invitations end, and what it wrote stays. Owners transfer first (system administrators).", changes: true, arguments: 1, flags: &[] },
    CommandSpec { name: "users reactivate", usage: "users reactivate <email> --yes", summary: "Lets a deactivated account sign in again with its password (system administrators).", changes: true, arguments: 1, flags: &[] },
    CommandSpec { name: "users anonymize", usage: "users anonymize <email> --yes", summary: "Removes the personal data of a deactivated account for good: address, name, password, picture, memberships, notices and conversations. What it wrote stays, credited to \"Former member\" (system administrators).", changes: true, arguments: 1, flags: &[] },
    CommandSpec { name: "backup list", usage: "backup list", summary: "Backups kept in the data folder, with the state of the last backup or restore.", changes: false, arguments: 0, flags: &[] },
    CommandSpec { name: "backup create", usage: "backup create --yes", summary: "Starts a backup of the database, stored files and key file; watch it with backup list.", changes: true, arguments: 0, flags: &[] },
    CommandSpec { name: "backup restore", usage: "backup restore <backup> <environment> --yes", summary: "Restores a backup into a new environment folder (it never touches the running one) and checks that it opens.", changes: true, arguments: 2, flags: &[] },
    CommandSpec { name: "backup reseal", usage: "backup reseal <backup> --yes", summary: "Seals a backup made with REPOMEMO_BACKUP_KEY_PREVIOUS again with the current REPOMEMO_BACKUP_KEY; watch it with backup list.", changes: true, arguments: 1, flags: &[] },
    CommandSpec { name: "backup delete", usage: "backup delete <backup> --yes", summary: "Deletes one backup.", changes: true, arguments: 1, flags: &[] },
    CommandSpec { name: "audit verify", usage: "audit verify", summary: "Walks the hash chain of the audit trail and names the first break (full system administrators).", changes: false, arguments: 0, flags: &[] },
    CommandSpec { name: "maintenance status", usage: "maintenance status", summary: "The last maintenance run and the next one.", changes: false, arguments: 0, flags: &[] },
    CommandSpec { name: "maintenance run", usage: "maintenance run --yes", summary: "Runs a full maintenance pass now.", changes: true, arguments: 0, flags: &[] },
    CommandSpec { name: "mail status", usage: "mail status", summary: "The mail server in use, whether sending is on, and what the outbox holds.", changes: false, arguments: 0, flags: &[] },
    CommandSpec { name: "mail test", usage: "mail test <address> --yes", summary: "Queues a test message to an address; its result is on the outbox entry (mail status) (system administrators).", changes: true, arguments: 1, flags: &[] },
    CommandSpec { name: "workspace list", usage: "workspace list", summary: "Every workspace on the server with its id (system administrators).", changes: false, arguments: 0, flags: &[] },
    CommandSpec { name: "workspace storage", usage: "workspace storage [--workspace id-or-name]", summary: "What each workspace stores against its allowance, or one workspace's largest files (system administrators).", changes: false, arguments: 0, flags: &["workspace"] },
    CommandSpec { name: "workspace partial", usage: "workspace partial <workspace>", summary: "The files of a workspace that were read only in part, with what was left out and why (system administrators). Files indexed before V0.14.16 say so once they are indexed again.", changes: false, arguments: 1, flags: &[] },
    CommandSpec { name: "workspace archive", usage: "workspace archive <workspace> on|off --yes", summary: "Makes a workspace read-only and keeps all of it, or opens it again (system administrators).", changes: true, arguments: 2, flags: &[] },
    CommandSpec { name: "workspace export", usage: "workspace export <workspace> --yes", summary: "Writes a workspace as an archive into the exports folder of the data folder (system administrators).", changes: true, arguments: 1, flags: &[] },
    CommandSpec { name: "workspace import", usage: "workspace import <file> --organization id-or-name [--name name] --yes", summary: "Makes a workspace from an archive in the exports folder. Without --yes the archive is read and checked (system administrators).", changes: true, arguments: 1, flags: &["organization", "name"] },
    CommandSpec { name: "workspace reindex", usage: "workspace reindex <workspace> --yes", summary: "Re-indexes the files of a workspace that the current indexer has not indexed, as a background job (system administrators). The workspace is its id or its name.", changes: true, arguments: 1, flags: &[] },
    CommandSpec { name: "repo list", usage: "repo list [--workspace id-or-name]", summary: "Linked repositories across the server, or in one workspace, with their sync state (system administrators).", changes: false, arguments: 0, flags: &["workspace"] },
    CommandSpec { name: "repo sync", usage: "repo sync <repository> --yes", summary: "Syncs a linked repository now, as a background job (system administrators). The repository is its id or its name.", changes: true, arguments: 1, flags: &[] },
    CommandSpec { name: "templates list", usage: "templates list", summary: "The workspace templates this server offers, built in and from REPOMEMO_TEMPLATES_DIR, and the files of that folder it left out.", changes: false, arguments: 0, flags: &[] },
    CommandSpec { name: "templates reload", usage: "templates reload --yes", summary: "Reads the files of REPOMEMO_TEMPLATES_DIR again now; a changed file is also noticed within 15 seconds.", changes: true, arguments: 0, flags: &[] },
    CommandSpec { name: "templates show", usage: "templates show <template>", summary: "What one template arranges: its tabs, cards, assistant, search weights, checks, map and repository rules.", changes: false, arguments: 1, flags: &[] },
    CommandSpec { name: "templates validate", usage: "templates validate <file>", summary: "Checks a template file on your machine with the rules the server applies to REPOMEMO_TEMPLATES_DIR. It runs in repomemo-console, which needs no sign-in for it.", changes: false, arguments: 1, flags: &[] },
    CommandSpec { name: "data check", usage: "data check --yes", summary: "Looks for records that name something gone, missing stored files and search tables that disagree, and repairs what can be worked out again (system administrators).", changes: true, arguments: 0, flags: &[] },
    CommandSpec { name: "data analyze", usage: "data analyze --yes", summary: "Refreshes the statistics the database plans its queries with, and says what it found (system administrators).", changes: true, arguments: 0, flags: &[] },
    CommandSpec { name: "data migrations", usage: "data migrations", summary: "The steps of the database's schema with when each was taken, newest first.", changes: false, arguments: 0, flags: &[] },
    CommandSpec { name: "data rebuild", usage: "data rebuild --yes", summary: "Builds the search tables again now, then the passages, symbols and links of every file from its content, in the background (system administrators).", changes: true, arguments: 0, flags: &[] },
    CommandSpec { name: "embeddings rebuild", usage: "embeddings rebuild <workspace> --yes", summary: "Removes a workspace's stored vectors and embeds every passage again with its embedding provider, in the background (system administrators).", changes: true, arguments: 1, flags: &[] },
    CommandSpec { name: "ai list", usage: "ai list", summary: "The AI connections and their models, without keys.", changes: false, arguments: 0, flags: &[] },
    CommandSpec { name: "ai test", usage: "ai test <connection>", summary: "Reaches the server of a connection and tries its key; no text of a workspace is sent (system administrators).", changes: false, arguments: 1, flags: &[] },
    CommandSpec { name: "ai check", usage: "ai check --yes", summary: "Tries every connection and model that is on, with questions of its own, and says which work; a cloud bills them (system administrators).", changes: true, arguments: 0, flags: &[] },
];

/// The kinds of work that can be paused, with their setting.
const PAUSES: &[(&str, &str)] = &[
    ("indexing", "pause_indexing"),
    ("embeddings", "pause_embeddings"),
    ("syncs", "pause_syncs"),
];
const RETRIED_KINDS: &[&str] = &["indexing", "embedding", "repo_sync", "connector_sync"];

/// A group name alone runs its first command.
const GROUP_DEFAULTS: &[(&str, &str)] = &[
    ("jobs", "jobs list"),
    ("settings", "settings list"),
    ("users", "users list"),
    ("tokens", "tokens list"),
    ("maintenance", "maintenance status"),
    ("audit", "audit verify"),
    ("backup", "backup list"),
    ("data", "data check"),
    ("mail", "mail status"),
    ("workspace", "workspace list"),
    ("repo", "repo list"),
    ("templates", "templates list"),
    ("ai", "ai list"),
];

// ---------------------------------------------------------------------------
// Parsing

/// A parsed line: words, `--flag value` options and the `--yes` confirmation.
#[derive(Debug, Default, PartialEq)]
struct Line {
    words: Vec<String>,
    flags: BTreeMap<String, String>,
    yes: bool,
}

impl Line {
    fn flag(&self, name: &str) -> Option<String> {
        self.flags.get(name).cloned()
    }

    fn limit(&self, default: i64) -> Result<i64, ApiError> {
        match self.flags.get("limit") {
            None => Ok(default),
            Some(value) => value
                .parse::<i64>()
                .ok()
                .filter(|limit| (1..=1000).contains(limit))
                .ok_or_else(|| ApiError::bad_request("--limit must be a number from 1 to 1000.")),
        }
    }
}

/// Splits a line on whitespace, keeping `"double"` and `'single'` quoted
/// parts together.
fn tokenize(line: &str) -> Result<Vec<String>, String> {
    let mut tokens = Vec::new();
    let mut current = String::new();
    let mut in_token = false;
    let mut quote = None;
    for character in line.chars() {
        match quote {
            Some(open) if character == open => quote = None,
            Some(_) => current.push(character),
            None if character == '"' || character == '\'' => {
                quote = Some(character);
                in_token = true;
            }
            None if character.is_whitespace() => {
                if in_token {
                    tokens.push(std::mem::take(&mut current));
                    in_token = false;
                }
            }
            None => {
                current.push(character);
                in_token = true;
            }
        }
    }
    if quote.is_some() {
        return Err("A quote is not closed.".to_owned());
    }
    if in_token {
        tokens.push(current);
    }
    Ok(tokens)
}

fn parse(line: &str) -> Result<Line, String> {
    let mut parsed = Line::default();
    let mut tokens = tokenize(line)?.into_iter();
    while let Some(token) = tokens.next() {
        if token == "--yes" || token == "-y" {
            parsed.yes = true;
        } else if let Some(option) = token.strip_prefix("--") {
            let (name, value) = match option.split_once('=') {
                Some((name, value)) => (name.to_owned(), value.to_owned()),
                None => {
                    let value = tokens.next().ok_or_else(|| format!("--{option} needs a value."))?;
                    (option.to_owned(), value)
                }
            };
            if name.is_empty() {
                return Err("An option has no name.".to_owned());
            }
            parsed.flags.insert(name.to_lowercase(), value);
        } else {
            parsed.words.push(token);
        }
    }
    Ok(parsed)
}

/// The command a line names, and the words after its name.
fn resolve(words: &[String]) -> Option<(&'static CommandSpec, &[String])> {
    let first = words.first()?.to_lowercase();
    if let Some(second) = words.get(1) {
        let name = format!("{first} {}", second.to_lowercase());
        if let Some(spec) = COMMANDS.iter().find(|spec| spec.name == name) {
            return Some((spec, &words[2..]));
        }
    }
    let name = GROUP_DEFAULTS
        .iter()
        .find(|(group, _)| *group == first && words.len() == 1)
        .map_or(first.as_str(), |(_, name)| *name);
    COMMANDS
        .iter()
        .find(|spec| spec.name == name)
        .map(|spec| (spec, &words[1..]))
}

fn usage_error(spec: &CommandSpec, problem: impl std::fmt::Display) -> ApiError {
    ApiError::bad_request(format!("{problem} Usage: {}", spec.usage))
}

fn check(spec: &CommandSpec, arguments: &[String], line: &Line) -> Result<(), ApiError> {
    if spec.name != "help" && arguments.len() != spec.arguments {
        return Err(usage_error(
            spec,
            format!("{} takes {} argument(s).", spec.name, spec.arguments),
        ));
    }
    if let Some(unknown) = line.flags.keys().find(|flag| !spec.flags.contains(&flag.as_str())) {
        return Err(usage_error(
            spec,
            format!("--{unknown} is not an option of {}.", spec.name),
        ));
    }
    Ok(())
}

// ---------------------------------------------------------------------------
// Answers

/// How the client should show `data`. Scripts can ignore it.
#[derive(Debug, Serialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
enum View {
    /// `data` is an array of objects; these fields are worth a column.
    Table { columns: &'static [&'static str] },
    /// `data` is an array of `[label, value]` pairs, in order.
    Facts,
    /// The summary says it all; `data` is there for `--json`.
    Text,
}

#[derive(Debug, Serialize)]
pub(crate) struct ConsoleResponse {
    command: &'static str,
    summary: String,
    /// Nothing changed because the line had no `--yes`.
    dry_run: bool,
    view: View,
    data: Value,
    /// Something changed: the line goes to the audit trail.
    #[serde(skip)]
    applied: bool,
}

fn answer(spec: &'static CommandSpec, summary: impl Into<String>, view: View, data: Value) -> ConsoleResponse {
    ConsoleResponse {
        command: spec.name,
        summary: summary.into(),
        dry_run: false,
        view,
        data,
        applied: false,
    }
}

fn applied(spec: &'static CommandSpec, summary: impl Into<String>, view: View, data: Value) -> ConsoleResponse {
    ConsoleResponse {
        applied: true,
        ..answer(spec, summary, view, data)
    }
}

fn dry_run(spec: &'static CommandSpec, summary: impl std::fmt::Display) -> ConsoleResponse {
    ConsoleResponse {
        dry_run: true,
        ..answer(
            spec,
            format!("{summary} Nothing changed: add --yes to run it."),
            View::Text,
            Value::Null,
        )
    }
}

fn to_json(value: impl Serialize) -> Result<Value, ApiError> {
    serde_json::to_value(value).map_err(ApiError::internal)
}

/// A value as a person would type it: strings without their quotes.
fn shown(value: &Value) -> String {
    match value {
        Value::String(text) => text.clone(),
        Value::Null => "none".to_owned(),
        other => other.to_string(),
    }
}

fn bytes(value: &Value) -> String {
    let bytes = value.as_f64().unwrap_or(0.0);
    let units = ["B", "KiB", "MiB", "GiB", "TiB"];
    let mut size = bytes;
    let mut unit = 0;
    while size >= 1024.0 && unit < units.len() - 1 {
        size /= 1024.0;
        unit += 1;
    }
    if unit == 0 {
        format!("{bytes} B")
    } else {
        format!("{size:.1} {}", units[unit])
    }
}

fn duration(seconds: u64) -> String {
    let (days, hours, minutes) = (seconds / 86_400, seconds % 86_400 / 3_600, seconds % 3_600 / 60);
    match (days, hours) {
        (0, 0) => format!("{minutes} min"),
        (0, _) => format!("{hours} h {minutes} min"),
        _ => format!("{days} d {hours} h"),
    }
}

fn maintenance_facts(status: &MaintenanceStatus) -> Value {
    let report = status.last_report.as_ref();
    let number = |pick: fn(&super::MaintenanceReport) -> String| report.map_or_else(|| "—".to_owned(), pick);
    json!([
        ["Running", status.running],
        [
            "Last run",
            status
                .last_finished_at
                .as_deref()
                .map_or("not since the server started".to_owned(), |at| format!(
                    "{at} ({})",
                    status.last_trigger.unwrap_or("scheduled")
                ))
        ],
        [
            "Next run",
            status.next_run_at.as_deref().unwrap_or("scheduled runs off")
        ],
        [
            "Stored files removed",
            number(|report| format!(
                "{} ({})",
                report.blobs_removed,
                bytes(&json!(report.blob_bytes_reclaimed))
            ))
        ],
        [
            "Cached previews removed",
            number(|report| report.previews_removed.to_string())
        ],
        ["Old jobs removed", number(|report| report.jobs_pruned.to_string())],
        [
            "Expired sessions removed",
            number(|report| report.refresh_tokens_purged.to_string())
        ],
        ["Failed steps", number(|report| report.failures.to_string())],
    ])
}

/// Where a template came from, in words.
fn template_source(template: &crate::templates::TemplateListed) -> String {
    match (template.source, &template.file) {
        ("custom", Some(file)) => format!("custom ({file})"),
        ("code", _) => "built into the server (code)".to_owned(),
        _ => "built into the server".to_owned(),
    }
}

/// A problem of a template file, with the place in the file and in the template when they are known.
fn template_issue_text(issue: &crate::templates::TemplateFileIssue) -> String {
    let place = match (issue.line, issue.column) {
        (Some(line), Some(column)) => format!(" (line {line}, column {column})"),
        (Some(line), None) => format!(" (line {line})"),
        _ => String::new(),
    };
    if issue.path.is_empty() {
        format!("{}{place}", issue.message)
    } else {
        format!("{}: {}{place}", issue.path, issue.message)
    }
}

/// Finds an account by email, or by id.
async fn find_account(state: &AppState, who: &str) -> Result<repomemo_domain::SharedUser, ApiError> {
    let by_email = state
        .storage
        .find_user_by_email(&who.to_lowercase())
        .await
        .map_err(map_storage_error)?;
    let found = match by_email {
        Some(user) => Some(user),
        None => state.storage.find_user(who).await.map_err(map_storage_error)?,
    };
    found.ok_or_else(|| ApiError::not_found(format!("No account has the email or id {who}.")))
}

// ---------------------------------------------------------------------------
// Handlers

#[derive(Debug, Deserialize)]
pub(crate) struct ConsoleRequest {
    command: String,
}

#[derive(Debug, Serialize)]
pub(crate) struct WelcomeResponse {
    /// The logo and lines every console shows when it opens.
    banner: &'static str,
    tagline: &'static str,
    tips: &'static str,
    version: &'static str,
    /// Who is signed in, as the console greets them.
    user: String,
    role: &'static str,
    /// The catalog, for help, completion and usage hints.
    commands: &'static [CommandSpec],
}

/// What a console shows when it opens: the same for the terminal client and
/// the web page.
pub(crate) async fn welcome(
    subject: AuthenticatedSubject,
    State(state): State<AppState>,
) -> Result<Json<WelcomeResponse>, ApiError> {
    require_system_admin(&subject)?;
    let user = state
        .storage
        .find_user(&subject.user_id)
        .await
        .map_err(map_storage_error)?
        .map(|user| match user.email {
            Some(email) => format!("{} <{email}>", user.display_name),
            None => user.display_name,
        })
        .unwrap_or_else(|| subject.user_id.clone());
    Ok(Json(WelcomeResponse {
        banner: repomemo_domain::console::CONSOLE_BANNER,
        tagline: repomemo_domain::console::CONSOLE_TAGLINE,
        tips: repomemo_domain::console::CONSOLE_TIPS,
        version: state.instance.version,
        user,
        role: if subject.is_system_admin {
            "system administrator"
        } else {
            "app administrator"
        },
        commands: COMMANDS,
    }))
}

/// The console's way into a handler that needs a signed-in session (see
/// `SessionSubject`): only when the console itself was opened with one, by
/// password in `repomemo-console` or in the web app, never with a token.
fn as_session(subject: AuthenticatedSubject) -> Result<SessionSubject, ApiError> {
    if subject.token.is_some() {
        return Err(ApiError::forbidden_because(
            "Changing run-time settings needs a signed-in session (the web app, or repomemo-console with a password); personal access tokens cannot.",
        ));
    }
    Ok(SessionSubject(subject))
}

/// Runs one command line.
pub(crate) async fn run(
    ReadingSubject(subject): ReadingSubject,
    State(state): State<AppState>,
    Json(request): Json<ConsoleRequest>,
) -> Result<Json<ConsoleResponse>, ApiError> {
    require_system_admin(&subject)?;
    let text = request.command.trim();
    if text.chars().count() > MAX_COMMAND_LENGTH {
        return Err(ApiError::bad_request(format!(
            "A command is at most {MAX_COMMAND_LENGTH} characters."
        )));
    }
    let line = parse(text).map_err(ApiError::bad_request)?;
    if line.words.is_empty() {
        return Err(ApiError::bad_request("Type a command, or help to list them."));
    }
    let (spec, arguments) = resolve(&line.words).ok_or_else(|| {
        ApiError::bad_request(format!(
            "{} is not a command. Type help to list them.",
            line.words.join(" ")
        ))
    })?;
    check(spec, arguments, &line)?;
    if spec.changes && line.yes && subject.token.as_ref().is_some_and(|token| token.read_only) {
        return Err(ApiError::forbidden_because(
            "This personal access token is read-only: it can run dry runs and lookups, not changes.",
        ));
    }
    if spec.changes && line.yes {
        super::require_system_change(&subject)?;
    }
    tracing::debug!(user_id = %subject.user_id, command = spec.name, "Console command");
    let response = execute(Run {
        state: &state,
        subject: &subject,
        spec,
        arguments,
        line: &line,
    })
    .await?;
    if response.applied {
        audit(
            &state,
            &subject,
            "console_command",
            format!("Ran `{text}` from the console."),
        )
        .await;
    }
    Ok(Json(response))
}

/// A command being run: what it was typed with, and for whom.
#[derive(Clone, Copy)]
struct Run<'a> {
    state: &'a AppState,
    subject: &'a AuthenticatedSubject,
    spec: &'static CommandSpec,
    arguments: &'a [String],
    line: &'a Line,
}

async fn execute(run: Run<'_>) -> Result<ConsoleResponse, ApiError> {
    match run.spec.name {
        "help" => operations::help(run).await,
        "templates list" => operations::templates_list(run).await,
        "templates reload" => operations::templates_reload(run).await,
        "templates show" => operations::templates_show(run).await,
        "status" => operations::status(run).await,
        "jobs list" => operations::jobs_list(run).await,
        "jobs pause" | "jobs resume" | "jobs drain" => operations::jobs_gate(run).await,
        "jobs retry" => operations::jobs_retry(run).await,
        "jobs cancel" => operations::jobs_cancel(run).await,
        "settings list" => operations::settings_list(run).await,
        "settings set" => operations::settings_set(run).await,
        "settings reset" => operations::settings_reset(run).await,
        "logs" => operations::logs_show(run).await,
        "users list" => people::users_list(run).await,
        "users cairn-admin" => people::users_cairn_admin(run).await,
        "users reset-link" => people::users_reset_link(run).await,
        "tokens list" => people::tokens_list(run).await,
        "users unlock" => people::users_unlock(run).await,
        "users signout" => people::users_signout(run).await,
        "users deactivate" => people::users_deactivate(run).await,
        "users reactivate" => people::users_reactivate(run).await,
        "users anonymize" => people::users_anonymize(run).await,
        "backup list" => upkeep::backup_list(run).await,
        "backup create" => upkeep::backup_create(run).await,
        "backup restore" => upkeep::backup_restore(run).await,
        "backup reseal" => upkeep::backup_reseal(run).await,
        "backup delete" => upkeep::backup_delete(run).await,
        "audit verify" => upkeep::audit_verify(run).await,
        "maintenance status" => upkeep::maintenance_status(run).await,
        "maintenance run" => upkeep::maintenance_run(run).await,
        "mail status" => upkeep::mail_status(run).await,
        "mail test" => upkeep::mail_test(run).await,
        "workspace list" => workspaces::workspace_list(run).await,
        "workspace storage" => workspaces::workspace_storage(run).await,
        "workspace partial" => workspaces::workspace_partial(run).await,
        "workspace archive" => workspaces::workspace_archive(run).await,
        "workspace export" => workspaces::workspace_export(run).await,
        "workspace import" => workspaces::workspace_import(run).await,
        "workspace reindex" => workspaces::workspace_reindex(run).await,
        "data check" => upkeep::data_check(run).await,
        "data analyze" => upkeep::data_analyze(run).await,
        "data migrations" => upkeep::data_migrations(run).await,
        "data rebuild" => upkeep::data_rebuild(run).await,
        "repo list" => workspaces::repo_list(run).await,
        "repo sync" => workspaces::repo_sync(run).await,
        "ai list" => models::ai_list(run).await,
        "ai test" => models::ai_test(run).await,
        "ai check" => models::ai_check(run).await,
        "embeddings rebuild" => models::embeddings_rebuild(run).await,
        "templates validate" => Err(ApiError::bad_request(
            "templates validate checks a file on your machine, so it runs in repomemo-console (it needs no sign-in): repomemo-console templates validate <file>.",
        )),
        other => Err(ApiError::internal(format!(
            "The console command {other} has no implementation"
        ))),
    }
}

/// Where the console writes archives and takes them from.
fn exports_folder(state: &AppState) -> std::path::PathBuf {
    std::path::Path::new(state.storage.data_dir()).join("exports")
}

/// A workspace by id, or by name when exactly one has it.
async fn find_workspace(state: &AppState, who: &str) -> Result<repomemo_domain::Workspace, ApiError> {
    let all = state.core.list_workspaces().await.map_err(map_storage_error)?;
    if let Some(found) = all.iter().find(|workspace| workspace.id == who) {
        return Ok(found.clone());
    }
    let named = all
        .iter()
        .filter(|workspace| workspace.name.eq_ignore_ascii_case(who))
        .collect::<Vec<_>>();
    match named.as_slice() {
        [only] => Ok((*only).clone()),
        [] => Err(ApiError::not_found(format!(
            "No workspace has the id or name {who}. Type workspace list to see them."
        ))),
        several => Err(ApiError::conflict(format!(
            "{} workspaces are named {who}; use the id: {}.",
            several.len(),
            several
                .iter()
                .map(|workspace| workspace.id.as_str())
                .collect::<Vec<_>>()
                .join(", ")
        ))),
    }
}

/// A linked repository by id, or by name when exactly one has it, with the
/// name of its workspace.
async fn find_repository(state: &AppState, who: &str) -> Result<(repomemo_domain::RepoSource, String), ApiError> {
    let mut found = Vec::new();
    for workspace in state.core.list_workspaces().await.map_err(map_storage_error)? {
        for source in state
            .core
            .list_repo_sources(&workspace.id)
            .await
            .map_err(map_storage_error)?
        {
            if source.id == who || source.name.eq_ignore_ascii_case(who) {
                found.push((source, workspace.name.clone()));
            }
        }
    }
    if let Some(index) = found.iter().position(|(source, _)| source.id == who) {
        return Ok(found.swap_remove(index));
    }
    match found.len() {
        0 => Err(ApiError::not_found(format!(
            "No repository has the id or name {who}. Type repo list to see them."
        ))),
        1 => Ok(found.remove(0)),
        count => Err(ApiError::conflict(format!(
            "{count} repositories are named {who}; use the id: {}.",
            found
                .iter()
                .map(|(source, workspace)| format!("{} (in {workspace})", source.id))
                .collect::<Vec<_>>()
                .join(", ")
        ))),
    }
}

fn spec_of(key: &str) -> Result<&'static super::SettingSpec, ApiError> {
    spec(key).ok_or_else(|| ApiError::not_found(format!("{key} is not a setting. Type settings list to see them.")))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn words(line: &str) -> Vec<String> {
        parse(line).unwrap().words
    }

    #[test]
    fn lines_are_split_into_words_options_and_confirmation() {
        let line = parse(r#"logs --level warn --grep "sign in failed" --category=security -y"#).unwrap();
        assert_eq!(line.words, ["logs"]);
        assert_eq!(line.flag("level").as_deref(), Some("warn"));
        assert_eq!(line.flag("grep").as_deref(), Some("sign in failed"));
        assert_eq!(line.flag("category").as_deref(), Some("security"));
        assert!(line.yes);
        assert_eq!(words("settings set 'a b'  c"), ["settings", "set", "a b", "c"]);
        assert_eq!(words(r#"say "it's""#), ["say", "it's"]);
        assert_eq!(words(r#"empty """#), ["empty", ""]);
        assert!(parse(r#"logs --grep "open"#).is_err(), "an unclosed quote");
        assert!(parse("logs --level").is_err(), "an option without its value");
    }

    #[test]
    fn commands_are_found_by_one_or_two_words() {
        let name = |line: &str| resolve(&words(line)).map(|(spec, arguments)| (spec.name, arguments.len()));
        assert_eq!(name("status"), Some(("status", 0)));
        assert_eq!(
            name("Jobs"),
            Some(("jobs list", 0)),
            "a group alone runs its first command"
        );
        assert_eq!(name("jobs cancel abc"), Some(("jobs cancel", 1)));
        assert_eq!(name("settings SET log_level debug"), Some(("settings set", 2)));
        assert_eq!(name("help jobs"), Some(("help", 1)));
        assert_eq!(name("jobs explode"), None);
        assert_eq!(name("rm -rf"), None);
    }

    #[test]
    fn arguments_and_options_are_checked_against_the_usage() {
        let checked = |text: &str| {
            let line = parse(text).unwrap();
            let (spec, arguments) = resolve(&line.words).unwrap();
            check(spec, arguments, &line).map_err(|error| error.message)
        };
        assert!(checked("jobs list --status failed --limit 5").is_ok());
        assert!(checked("jobs list --stauts failed")
            .unwrap_err()
            .contains("--stauts is not an option"));
        assert!(checked("jobs cancel")
            .unwrap_err()
            .contains("Usage: jobs cancel <job-id>"));
        assert!(checked("status now").is_err());
        assert!(checked("maintenance run --yes").is_ok(), "--yes is accepted everywhere");
        assert!(checked("help settings set").is_ok(), "help takes any words");
    }

    #[test]
    fn every_command_has_an_implementation_and_changes_ask_for_yes() {
        for command in COMMANDS {
            assert!(command.usage.starts_with(command.name), "{}", command.name);
            assert_eq!(command.changes, command.usage.ends_with("--yes"), "{}", command.name);
        }
        for (group, name) in GROUP_DEFAULTS {
            assert!(COMMANDS
                .iter()
                .any(|command| command.name == *name && name.starts_with(group)));
        }
    }

    #[test]
    fn sizes_and_durations_read_well() {
        assert_eq!(bytes(&json!(512)), "512 B");
        assert_eq!(bytes(&json!(1536)), "1.5 KiB");
        assert_eq!(duration(59), "0 min");
        assert_eq!(duration(3_660), "1 h 1 min");
        assert_eq!(duration(90_000), "1 d 1 h");
    }
}
