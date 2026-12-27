//! Connectors: trackers whose issues become evidence (roadmap F17a, V0.2.27,
//! decision 12).
//!
//! A connector is a source of type `connector`. The first one reads GitHub
//! issues and pull requests (github.com or GitHub Enterprise Server) with an
//! optional read-only token: each issue, with its comments, and each pull
//! request, with its commits, reviews and discussion, becomes one markdown
//! artifact that is indexed like any file, searchable and citable. Syncs are
//! incremental (the tracker's `since`, oldest update first, so an interrupted
//! sync resumes). A closed issue or an abandoned pull request becomes
//! *outdated* and a reopened one active again; a merged pull request stays.
//!
//! GitLab (V0.2.29) lives in [`gitlab`]: the same model, reshaped to the
//! records the renderers here read.
//!
//! Outside rules (S6): the API host must be on `REPOMEMO_GIT_ALLOWED_HOSTS`
//! like repository hosts, only `https` is spoken (plain `http` only to this
//! machine, for a tracker running beside the server), redirects are not
//! followed, the token only ever goes to the host it was entered for, and a
//! response over 20 MiB is refused.

use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Duration;

use anyhow::{Context, Result};
use repomemo_domain::{
    ArtifactType, ConnectorAccessCheck, ConnectorHealth, ConnectorPreview, ConnectorProblem, ConnectorQuarantine,
    ConnectorSource, ConnectorSyncReport, IndexingJobStatus, Source, CONNECTOR_SYNC_JOB_KIND,
};
use repomemo_indexer::INDEXER_VERSION;
use repomemo_storage::{ConnectorItemOutcome, ConnectorItemWrite, StorageEngine};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

use crate::RepoMemoCore;

mod gitlab;
mod jira;
use gitlab::{parse_gitlab_link, project_id};
use jira::parse_jira_link;

/// Issues read in one sync before it stops and resumes at the next.
const MAX_PAGES_PER_SYNC: usize = 30;
const PER_PAGE: usize = 100;
/// Comment pages read for one issue (500 comments).
const MAX_COMMENT_PAGES: usize = 5;
const MAX_BODY_CHARS: usize = 100_000;
const MAX_COMMENT_CHARS: usize = 20_000;
const MAX_RESPONSE_BYTES: usize = 20 * 1024 * 1024;
/// Requests one sync makes before it stops and resumes at the next (a pull
/// request alone takes five), so a large tracker cannot use up the token's
/// hourly allowance in one go.
const MAX_REQUESTS_PER_SYNC: usize = 500;
/// Commits listed for one pull request.
const MAX_PULL_COMMITS: usize = 250;
const REQUEST_TIMEOUT: Duration = Duration::from_secs(30);

/// Why a tracker asked a connector to stop. It rides on the error as its
/// context, so the message a person reads stays the error's own.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Pause {
    /// The token was refused: syncing resumes when it is replaced.
    TokenRefused,
    /// The rate limit is reached: syncing resumes after this many seconds.
    RateLimited { seconds: u64 },
}

impl std::fmt::Display for Pause {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("the tracker asked for a pause")
    }
}

/// How a tracker denied a request for the partition (V0.8.2). It rides on the
/// error as its context, like [`Pause`]. A denial is not yet a loss of access:
/// it is checked a second time before anything is held back.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Denial {
    /// `401`: the token is no longer accepted.
    Unauthorized,
    /// `403` with allowance left: the token cannot read the partition.
    Forbidden,
    /// `404`: the tracker does not know the partition, or hides it.
    NotFound,
}

impl Denial {
    fn reason(self) -> &'static str {
        match self {
            Denial::Unauthorized => "access_revoked",
            Denial::Forbidden => "access_denied",
            Denial::NotFound => "not_found",
        }
    }
}

impl std::fmt::Display for Denial {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("the tracker denied access")
    }
}

/// A wait of at most this is made inside the request; a longer one pauses the
/// connector.
const MAX_INLINE_WAIT_SECS: u64 = 30;
/// The longest pause taken from a tracker's answer.
const MAX_PAUSE_SECS: u64 = 24 * 60 * 60;

/// Where a tracker is: derived from the link a person typed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct TrackerTarget {
    /// `github` or `gitlab`.
    pub provider: String,
    /// `https://api.github.com`, `https://host/api/v3` for Enterprise, or
    /// `https://host/api/v4` for GitLab.
    pub api_base: String,
    pub owner: String,
    pub repo: String,
    /// The link, normalised: what the connector is unique by.
    pub location: String,
    pub host: String,
    pub port: Option<u16>,
}

/// What a connector source keeps in `sources.metadata_json`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
struct ConnectorMetadata {
    #[serde(default)]
    provider: String,
    #[serde(default)]
    api_base: String,
    #[serde(default)]
    owner: String,
    #[serde(default)]
    repo: String,
    /// The tracker's update time of the last item stored: the next sync asks
    /// for what changed since. GitHub has one feed for issues and pull
    /// requests; GitLab has two, and merge requests use `pulls_cursor`.
    #[serde(default)]
    cursor: Option<String>,
    #[serde(default)]
    pulls_cursor: Option<String>,
    #[serde(default)]
    last_synced_at: Option<String>,
    /// The last sync that read everything and indexed everything.
    #[serde(default)]
    last_complete_at: Option<String>,
    #[serde(default)]
    last_error: Option<String>,
    #[serde(default)]
    last_report: Option<ConnectorSyncReport>,
    /// Set while the connector has stopped by itself.
    #[serde(default)]
    paused: Option<PausedInfo>,
    /// Who approved sharing the copy with the whole workspace, and when.
    #[serde(default)]
    sharing_approved_by: Option<String>,
    #[serde(default)]
    sharing_approved_at: Option<String>,
}

/// With no successful sync for this long a connector reads `stale`.
const STALE_AFTER_SECS: i64 = 24 * 60 * 60;

/// Reads a connector's state in words an operator can act on (V0.8.3): the
/// first line that applies wins, from the most serious.
fn connector_health(
    metadata: &ConnectorMetadata,
    status: &str,
    items_kept: i64,
    quarantined: bool,
    syncing: bool,
    now: chrono::DateTime<chrono::Utc>,
) -> ConnectorHealth {
    let report = metadata.last_report.clone().unwrap_or_default();
    let stale = metadata.last_synced_at.as_deref().is_some_and(|at| {
        chrono::DateTime::parse_from_rfc3339(at)
            .map(|at| (now - at.with_timezone(&chrono::Utc)).num_seconds() > STALE_AFTER_SECS)
            .unwrap_or(false)
    });
    let problem = metadata.last_error.as_deref().map(classify_problem);
    let (state, summary) = if quarantined {
        (
            "quarantined",
            "Access to the source was lost: the copied items are held back until an administrator releases them.",
        )
    } else if status == "paused" || metadata.paused.is_some() {
        (
            "paused",
            "The tracker asked the connector to wait, or refused the token: it resumes by itself or when the token is replaced.",
        )
    } else if syncing || status == "syncing" {
        ("syncing", "A sync is running.")
    } else if status == "error" {
        (
            "failed",
            "The last sync failed. What it stored is kept and the next sync resumes after it.",
        )
    } else if metadata.last_synced_at.is_none() {
        ("pending", "Nothing has been read yet.")
    } else if report.more_to_fetch || report.index_failed > 0 {
        (
            "partial",
            "The copy is behind: the last sync stopped at its limit or could not index some items. The next sync carries on.",
        )
    } else if stale {
        (
            "stale",
            "No sync has finished for over a day, so the copy may be out of date.",
        )
    } else {
        ("complete", "Everything the tracker reported has been read and indexed.")
    };
    let mut exclusions = vec![
        format!(
            "Comments: the first {} of each item are kept",
            MAX_COMMENT_PAGES * PER_PAGE
        ),
        format!("Commits: the first {MAX_PULL_COMMITS} of each pull or merge request are listed"),
        format!(
            "A sync reads at most {MAX_PAGES_PER_SYNC} pages and {MAX_REQUESTS_PER_SYNC} requests; the rest follows on the next sync"
        ),
        format!("Text longer than {MAX_BODY_CHARS} characters is cut"),
        "Attachments, images and code are not copied".to_owned(),
    ];
    match metadata.provider.as_str() {
        "gitlab" => exclusions.push("System notes (label and assignment changes) are not copied".to_owned()),
        "jira" => {
            exclusions.push(
                "Status, assignee and priority are Jira's: nothing is sent back, and the next sync shows Jira's value"
                    .to_owned(),
            );
            exclusions.push(
                "Only the first 100 comments of an issue, plain text of descriptions, no attachments, work logs, sub-task trees or custom fields; an issue with a security level is skipped".to_owned(),
            );
        }
        _ => {}
    }
    ConnectorHealth {
        state: state.to_owned(),
        summary: summary.to_owned(),
        last_success_at: metadata.last_synced_at.clone(),
        last_complete_at: metadata.last_complete_at.clone(),
        stale_after_seconds: STALE_AFTER_SECS,
        items_kept,
        items_seen_last_sync: report.items_seen,
        backlog: report.more_to_fetch,
        index_failed: report.index_failed,
        resume_from: metadata.cursor.clone(),
        exclusions,
        problem: problem.filter(|_| matches!(state, "failed" | "paused" | "quarantined")),
    }
}

/// Names the kind of an error from the words the tracker client uses, and the step that recovers from it.
fn classify_problem(message: &str) -> ConnectorProblem {
    let (kind, action) = if message.contains("refused the token") {
        (
            "token",
            "Replace the token with the Token button; syncing resumes after it is tried against the tracker.",
        )
    } else if message.contains("rate limit") {
        ("rate_limit", "Wait: syncing resumes by itself when the limit resets.")
    } else if message.contains("could not be reached") {
        (
            "unreachable",
            "Check the tracker's address and the server's network, then choose Sync now.",
        )
    } else if message.contains("does not know this repository") {
        (
            "not_found",
            "Check that the repository still exists and that the token can see it.",
        )
    } else if message.contains("cannot read this repository") {
        (
            "forbidden",
            "Give the token read access to issues, then choose Sync now.",
        )
    } else {
        (
            "other",
            "Choose Sync now to retry. What was stored is kept, and a retry stores nothing twice.",
        )
    };
    ConnectorProblem {
        kind: kind.to_owned(),
        message: message.chars().take(300).collect(),
        action: action.to_owned(),
    }
}

/// A connector the tracker asked to stop (see [`Pause`]).
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
struct PausedInfo {
    reason: String,
    /// When syncing may resume by itself; none for a refused token.
    #[serde(default)]
    until: Option<String>,
}

impl ConnectorMetadata {
    fn of(source: &Source) -> Self {
        serde_json::from_value(source.metadata.clone()).unwrap_or_default()
    }

    fn to_value(&self) -> Value {
        serde_json::to_value(self).unwrap_or_else(|_| json!({}))
    }
}

/// `https://github.com/acme/app(.git)` or an Enterprise address of the same
/// shape. `http` is accepted for `localhost` and loopback addresses only.
pub(crate) fn parse_github_link(link: &str) -> Result<TrackerTarget> {
    let text = link.trim().trim_end_matches('/');
    let (scheme, rest) = text.split_once("://").ok_or_else(|| {
        repomemo_domain::invalid!("Enter the address of the repository, such as https://github.com/acme/app.")
    })?;
    let scheme = scheme.to_ascii_lowercase();
    if scheme != "https" && scheme != "http" {
        repomemo_domain::bail_invalid!("Only https addresses can be connected.");
    }
    if text
        .chars()
        .any(|c| c.is_control() || c.is_whitespace() || c == '?' || c == '#' || c == '@' || c == '\\')
    {
        repomemo_domain::bail_invalid!("That is not the address of a repository.");
    }
    let (authority, path) = rest
        .split_once('/')
        .ok_or_else(|| repomemo_domain::invalid!("The address needs the owner and the repository after the host."))?;
    let (host, port) = match authority.rsplit_once(':') {
        Some((host, port)) if !host.contains(':') || host.starts_with('[') => {
            let port = port
                .parse::<u16>()
                .map_err(|_| repomemo_domain::invalid!("The port is a number from 1 to 65535."))?;
            (host.trim_matches(['[', ']']).to_ascii_lowercase(), Some(port))
        }
        _ => (authority.to_ascii_lowercase(), None),
    };
    let local = matches!(host.as_str(), "localhost" | "127.0.0.1" | "::1");
    if scheme == "http" && !local {
        repomemo_domain::bail_invalid!("Only https addresses can be connected.");
    }
    let segments = path
        .split('/')
        .filter(|segment| !segment.is_empty())
        .collect::<Vec<_>>();
    let [owner, repo] = segments.as_slice() else {
        repomemo_domain::bail_invalid!("The address needs the owner and the repository after the host.");
    };
    let repo = repo.strip_suffix(".git").unwrap_or(repo);
    let valid = |name: &str| {
        !name.is_empty()
            && name.len() <= 100
            && name
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '.'))
            && !name.starts_with('.')
    };
    if !valid(owner) || !valid(repo) {
        repomemo_domain::bail_invalid!("That is not the address of a repository.");
    }
    let host_port = match port {
        Some(port) => format!("{host}:{port}"),
        None => host.clone(),
    };
    let api_base = if host == "github.com" || host == "www.github.com" {
        "https://api.github.com".to_owned()
    } else {
        format!("{scheme}://{host_port}/api/v3")
    };
    Ok(TrackerTarget {
        provider: "github".to_owned(),
        api_base,
        owner: (*owner).to_owned(),
        repo: repo.to_owned(),
        location: format!("{scheme}://{host_port}/{owner}/{repo}"),
        host: if host == "github.com" || host == "www.github.com" {
            "api.github.com".to_owned()
        } else {
            host
        },
        port: if host_is_github(&authority.to_ascii_lowercase()) {
            None
        } else {
            port
        },
    })
}

fn host_is_github(authority: &str) -> bool {
    authority == "github.com" || authority == "www.github.com"
}

/// `github` or `gitlab`, told by the person's choice or by the address: a
/// host with `gitlab` in its name is GitLab, and any other is GitHub (or
/// GitHub Enterprise Server).
pub(crate) fn parse_tracker_link(link: &str, provider: Option<&str>) -> Result<TrackerTarget> {
    let provider = match provider.map(str::trim).filter(|value| !value.is_empty()) {
        Some("github") => "github",
        Some("gitlab") => "gitlab",
        Some("jira") => "jira",
        Some(_) => repomemo_domain::bail_invalid!("The tracker is GitHub, GitLab or Jira."),
        None => {
            let host = link
                .split_once("://")
                .map(|(_, rest)| rest.split('/').next().unwrap_or_default().to_ascii_lowercase())
                .unwrap_or_default();
            if host.contains("gitlab") {
                "gitlab"
            } else if host
                .split(':')
                .next()
                .is_some_and(|name| name.ends_with(".atlassian.net"))
            {
                "jira"
            } else {
                "github"
            }
        }
    };
    target_of(provider, link)
}

/// The target a stored connector reads, from its provider and its address.
fn target_of(provider: &str, location: &str) -> Result<TrackerTarget> {
    match provider {
        "gitlab" => parse_gitlab_link(location),
        "jira" => parse_jira_link(location),
        _ => parse_github_link(location),
    }
}

/// The address that describes a project (repository) and answers whether the
/// token can see it.
fn project_url(target: &TrackerTarget) -> String {
    if target.provider == "jira" {
        format!("{}/project/{}", target.api_base, target.repo)
    } else if target.provider == "gitlab" {
        format!("{}/projects/{}", target.api_base, project_id(target))
    } else {
        format!("{}/repos/{}/{}", target.api_base, target.owner, target.repo)
    }
}

/// A GitHub REST client for one target.
struct GitHub {
    http: reqwest::Client,
    api_base: String,
    token: Option<String>,
    /// GitLab: the token goes in `PRIVATE-TOKEN` and no GitHub headers are sent.
    gitlab: bool,
    /// Jira Cloud: the token is `email:token`, sent as basic authentication.
    jira: bool,
    /// Requests made so far.
    calls: AtomicUsize,
}

impl GitHub {
    fn new(api_base: &str, token: Option<String>) -> Result<Self> {
        let http = reqwest::Client::builder()
            // No environment proxy, and names resolve only to addresses a tracker may use (V0.11.238, audit SA-15).
            .no_proxy()
            .dns_resolver(repomemo_ai::checked_dns_resolver())
            .redirect(reqwest::redirect::Policy::none())
            .timeout(REQUEST_TIMEOUT)
            .user_agent("RepoMemo")
            .build()
            .context("the HTTP client could not be created")?;
        Ok(Self {
            http,
            api_base: api_base.trim_end_matches('/').to_owned(),
            token,
            gitlab: false,
            jira: false,
            calls: AtomicUsize::new(0),
        })
    }

    fn calls(&self) -> usize {
        self.calls.load(Ordering::Relaxed)
    }

    /// One GET, as JSON, and the address of the next page when there is one.
    /// A next page on another host is never followed, so the token cannot be
    /// sent there.
    async fn get(&self, url: &str) -> Result<(Value, Option<String>)> {
        let mut attempt = 0;
        loop {
            match self.get_once(url).await {
                Err(error) => match error.downcast_ref::<Pause>() {
                    // A short wait is honoured here; a long one pauses the
                    // connector for its caller.
                    Some(Pause::RateLimited { seconds }) if *seconds <= MAX_INLINE_WAIT_SECS && attempt < 2 => {
                        attempt += 1;
                        tokio::time::sleep(Duration::from_secs((*seconds).max(1))).await;
                    }
                    _ => return Err(error),
                },
                found => return found,
            }
        }
    }

    async fn get_once(&self, url: &str) -> Result<(Value, Option<String>)> {
        if !inside_api(url, &self.api_base) {
            repomemo_domain::bail_invalid!("The tracker pointed to an address outside its own API.");
        }
        self.calls.fetch_add(1, Ordering::Relaxed);
        let mut request = self.http.get(url);
        if self.jira {
            request = request.header("Accept", "application/json");
            if let Some(token) = &self.token {
                let (email, secret) = jira::split_jira_token(token)?;
                request = request.basic_auth(email, Some(secret));
            }
        } else if self.gitlab {
            request = request.header("Accept", "application/json");
            if let Some(token) = &self.token {
                request = request.header("PRIVATE-TOKEN", token);
            }
        } else {
            request = request
                .header("Accept", "application/vnd.github+json")
                .header("X-GitHub-Api-Version", "2022-11-28");
            if let Some(token) = &self.token {
                request = request.bearer_auth(token);
            }
        }
        let response = request.send().await.map_err(|error| {
            // The error text can carry the address, never the token.
            repomemo_domain::invalid!("The tracker could not be reached: {}", error.without_url())
        })?;
        let status = response.status();
        let remaining = response
            .headers()
            .get("x-ratelimit-remaining")
            .or_else(|| response.headers().get("ratelimit-remaining"))
            .and_then(|value| value.to_str().ok())
            .map(str::to_owned);
        let retry_after = retry_after_seconds(response.headers());
        let next = response
            .headers()
            .get("link")
            .and_then(|value| value.to_str().ok())
            .and_then(next_link);
        if !status.is_success() {
            if status.as_u16() == 401 {
                return Err(repomemo_domain::invalid!(
                    "The tracker refused the token. Check that it is valid, not expired, and can read issues."
                )
                .context(Pause::TokenRefused)
                .context(Denial::Unauthorized));
            }
            if status.as_u16() == 429 || (status.as_u16() == 403 && remaining.as_deref() == Some("0")) {
                let seconds = retry_after.unwrap_or(60).clamp(1, MAX_PAUSE_SECS);
                return Err(repomemo_domain::invalid!(
                    "The tracker's rate limit is reached. Syncing resumes in {}.",
                    if seconds >= 120 {
                        format!("{} minutes", seconds.div_ceil(60))
                    } else {
                        format!("{seconds} seconds")
                    }
                )
                .context(Pause::RateLimited { seconds }));
            }
            if status.as_u16() == 403 {
                return Err(repomemo_domain::invalid!(
                    "The tracker refused the request: the token cannot read this repository's issues."
                )
                .context(Denial::Forbidden));
            }
            if status.as_u16() == 404 {
                return Err(repomemo_domain::invalid!(
                    "The tracker does not know this repository, or the token cannot see it."
                )
                .context(Denial::NotFound));
            }
            repomemo_domain::bail_invalid!("The tracker answered {status}.");
        }
        let bytes = read_capped(response).await?;
        let value = serde_json::from_slice::<Value>(&bytes).context("the tracker's answer is not JSON")?;
        Ok((value, next))
    }
}

/// The body of an answer, read piece by piece so a tracker that sends without end is stopped at
/// the cap instead of filling memory (review S4-5).
async fn read_capped(mut response: reqwest::Response) -> Result<Vec<u8>> {
    if response
        .content_length()
        .is_some_and(|length| length > MAX_RESPONSE_BYTES as u64)
    {
        repomemo_domain::bail_invalid!("The tracker's answer is too large.");
    }
    let mut bytes = Vec::new();
    while let Some(chunk) = response
        .chunk()
        .await
        .context("the tracker's answer could not be read")?
    {
        if bytes.len() + chunk.len() > MAX_RESPONSE_BYTES {
            repomemo_domain::bail_invalid!("The tracker's answer is too large.");
        }
        bytes.extend_from_slice(&chunk);
    }
    Ok(bytes)
}

/// How long a tracker asks to wait: `Retry-After` in seconds, or the time its
/// limit resets (`X-RateLimit-Reset` for GitHub, `RateLimit-Reset` for GitLab,
/// both in epoch seconds).
fn retry_after_seconds(headers: &reqwest::header::HeaderMap) -> Option<u64> {
    let number = |name: &str| {
        headers
            .get(name)
            .and_then(|value| value.to_str().ok())
            .and_then(|value| value.trim().parse::<u64>().ok())
    };
    if let Some(seconds) = number("retry-after") {
        return Some(seconds);
    }
    let reset = number("x-ratelimit-reset").or_else(|| number("ratelimit-reset"))?;
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|elapsed| elapsed.as_secs())
        .unwrap_or(0);
    // A reset that is already behind us still asks for a moment.
    Some(reset.saturating_sub(now).max(1))
}

/// The `rel="next"` address of a `Link` header.
fn next_link(header: &str) -> Option<String> {
    header.split(',').find_map(|part| {
        let (url, rel) = part.split_once(';')?;
        rel.contains("rel=\"next\"")
            .then(|| url.trim().trim_start_matches('<').trim_end_matches('>').to_owned())
    })
}

fn text_of(value: &Value, key: &str) -> String {
    value.get(key).and_then(Value::as_str).unwrap_or_default().to_owned()
}

fn user_of(value: &Value, key: &str) -> String {
    value
        .get(key)
        .and_then(|user| user.get("login"))
        .and_then(Value::as_str)
        .unwrap_or("ghost")
        .to_owned()
}

fn clip(text: &str, max: usize) -> String {
    if text.chars().count() <= max {
        text.to_owned()
    } else {
        let mut clipped = text.chars().take(max).collect::<String>();
        clipped.push_str("\n\n[… cut off]");
        clipped
    }
}

/// The markdown an issue becomes: its details, body and discussion.
pub(crate) fn render_issue(owner: &str, repo: &str, issue: &Value, comments: &[Value]) -> String {
    let number = issue.get("number").and_then(Value::as_i64).unwrap_or(0);
    let labels = issue
        .get("labels")
        .and_then(Value::as_array)
        .map(|labels| {
            labels
                .iter()
                .filter_map(|label| label.get("name").and_then(Value::as_str).or_else(|| label.as_str()))
                .collect::<Vec<_>>()
                .join(", ")
        })
        .unwrap_or_default();
    let assignees = issue
        .get("assignees")
        .and_then(Value::as_array)
        .map(|people| {
            people
                .iter()
                .filter_map(|person| person.get("login").and_then(Value::as_str))
                .map(|login| format!("@{login}"))
                .collect::<Vec<_>>()
                .join(", ")
        })
        .unwrap_or_default();
    let mut out = format!("# {}\n\n", text_of(issue, "title"));
    out.push_str(&format!(
        "Issue #{number} in {owner}/{repo} · {} · opened by @{} on {}",
        text_of(issue, "state"),
        user_of(issue, "user"),
        text_of(issue, "created_at")
    ));
    if let Some(closed) = issue.get("closed_at").and_then(Value::as_str) {
        out.push_str(&format!(" · closed {closed}"));
    }
    out.push('\n');
    if !labels.is_empty() {
        out.push_str(&format!("\nLabels: {labels}\n"));
    }
    if !assignees.is_empty() {
        out.push_str(&format!("\nAssignees: {assignees}\n"));
    }
    let url = text_of(issue, "html_url");
    if !url.is_empty() {
        out.push_str(&format!("\n{url}\n"));
    }
    let body = text_of(issue, "body");
    if !body.trim().is_empty() {
        out.push_str(&format!("\n{}\n", clip(body.trim(), MAX_BODY_CHARS)));
    }
    if !comments.is_empty() {
        out.push_str("\n## Discussion\n");
        for comment in comments {
            out.push_str(&format!(
                "\n### @{} · {}\n\n{}\n",
                user_of(comment, "user"),
                text_of(comment, "created_at"),
                clip(text_of(comment, "body").trim(), MAX_COMMENT_CHARS)
            ));
        }
    }
    out
}

/// The most text of changed lines one pull request keeps.
const MAX_DIFF_CHARS: usize = 60_000;

/// The added and removed lines of each file, so why a line changed is found by its code.
fn changed_lines(files: &[Value]) -> String {
    let mut out = String::new();
    for file in files {
        let lines: Vec<&str> = text_of_ref(file, "patch")
            .lines()
            .filter(|line| line.starts_with(['+', '-']) && !line.starts_with("+++") && !line.starts_with("---"))
            .collect();
        if lines.is_empty() {
            continue;
        }
        // A fence longer than any in the lines keeps a changed Markdown file from ending the block.
        out.push_str(&format!(
            "\n### {}\n\n~~~~~~diff\n{}\n~~~~~~\n",
            text_of_ref(file, "filename"),
            lines.join("\n")
        ));
        if out.len() > MAX_DIFF_CHARS {
            break;
        }
    }
    if out.is_empty() {
        return out;
    }
    format!("\n## Changes\n{}", clip(&out, MAX_DIFF_CHARS))
}

fn text_of_ref<'a>(value: &'a Value, key: &str) -> &'a str {
    value.get(key).and_then(Value::as_str).unwrap_or_default()
}

/// Everything a pull request is made of beyond its description.
pub(crate) struct PullDetail {
    pull: Value,
    commits: Vec<Value>,
    reviews: Vec<Value>,
    review_comments: Vec<Value>,
    comments: Vec<Value>,
    /// The changed files of a merged one, each with `filename` and `patch` (V0.14.136).
    files: Vec<Value>,
}

impl PullDetail {
    fn merged(&self) -> bool {
        self.pull.get("merged").and_then(Value::as_bool).unwrap_or(false)
            || self.pull.get("merged_at").is_some_and(|value| !value.is_null())
    }

    /// The reviewers' standing: only an approval or a request for changes counts, a later one by the same
    /// person replaces an earlier one, and a dismissed review takes the person's word back; comments alone
    /// change nothing.
    fn review_outcome(&self) -> ReviewOutcome {
        let mut standing: Vec<(String, bool)> = Vec::new();
        for review in &self.reviews {
            let person = user_of(review, "user");
            let approved = match text_of(review, "state").to_uppercase().as_str() {
                "APPROVED" => true,
                "CHANGES_REQUESTED" => false,
                "DISMISSED" => {
                    standing.retain(|(who, _)| *who != person);
                    continue;
                }
                _ => continue,
            };
            standing.retain(|(who, _)| *who != person);
            standing.push((person, approved));
        }
        let by = |wanted: bool| {
            standing
                .iter()
                .filter(|(_, approved)| *approved == wanted)
                .map(|(person, _)| person.clone())
                .collect()
        };
        ReviewOutcome {
            approved_by: by(true),
            changes_requested_by: by(false),
        }
    }

    /// The full commit ids, oldest first as the tracker lists them.
    fn commit_ids(&self) -> Vec<String> {
        self.commits
            .iter()
            .filter_map(|commit| commit.get("sha").and_then(Value::as_str).map(str::to_owned))
            .collect()
    }
}

/// Where a pull request stands with its reviewers: who approved it and who asked for changes, by each
/// reviewer's latest word (V0.3.21).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(crate) struct ReviewOutcome {
    pub(crate) approved_by: Vec<String>,
    pub(crate) changes_requested_by: Vec<String>,
}

impl ReviewOutcome {
    /// The line the pull request's text carries; none when nobody has decided.
    fn line(&self) -> Option<String> {
        let names = |people: &[String]| {
            people
                .iter()
                .map(|person| format!("@{person}"))
                .collect::<Vec<_>>()
                .join(", ")
        };
        let mut parts = Vec::new();
        if !self.approved_by.is_empty() {
            parts.push(format!("approved by {}", names(&self.approved_by)));
        }
        if !self.changes_requested_by.is_empty() {
            parts.push(format!("changes requested by {}", names(&self.changes_requested_by)));
        }
        (!parts.is_empty()).then(|| format!("Review: {}", parts.join(" · ")))
    }
}

/// The markdown a pull request becomes: its details, description, commits,
/// reviews, inline review comments and discussion.
pub(crate) fn render_pull(owner: &str, repo: &str, issue: &Value, detail: &PullDetail) -> String {
    let pull = &detail.pull;
    let number = issue.get("number").and_then(Value::as_i64).unwrap_or(0);
    let state = if detail.merged() {
        "merged".to_owned()
    } else {
        text_of(issue, "state")
    };
    let branch = |side: &str| {
        pull.get(side)
            .and_then(|value| value.get("ref"))
            .and_then(Value::as_str)
            .unwrap_or("?")
            .to_owned()
    };
    let mut out = format!("# {}\n\n", text_of(issue, "title"));
    out.push_str(&format!(
        "Pull request #{number} in {owner}/{repo} · {state} · opened by @{} on {} · {} ← {}",
        user_of(issue, "user"),
        text_of(issue, "created_at"),
        branch("base"),
        branch("head")
    ));
    if let Some(merged) = pull.get("merged_at").and_then(Value::as_str) {
        out.push_str(&format!(" · merged {merged}"));
    }
    out.push('\n');
    let figure = |key: &str| pull.get(key).and_then(Value::as_i64).unwrap_or(0);
    out.push_str(&format!(
        "\n{} commits · {} files changed · +{} −{}\n",
        figure("commits"),
        figure("changed_files"),
        figure("additions"),
        figure("deletions")
    ));
    if let Some(line) = detail.review_outcome().line() {
        out.push_str(&format!("\n{line}\n"));
    }
    let url = text_of(issue, "html_url");
    if !url.is_empty() {
        out.push_str(&format!("\n{url}\n"));
    }
    let body = text_of(issue, "body");
    if !body.trim().is_empty() {
        out.push_str(&format!("\n{}\n", clip(body.trim(), MAX_BODY_CHARS)));
    }
    if !detail.commits.is_empty() {
        out.push_str("\n## Commits\n\n");
        for commit in &detail.commits {
            let sha = text_of(commit, "sha");
            let message = commit
                .get("commit")
                .and_then(|inner| inner.get("message"))
                .and_then(Value::as_str)
                .unwrap_or_default()
                .lines()
                .next()
                .unwrap_or_default();
            let author = commit
                .get("commit")
                .and_then(|inner| inner.get("author"))
                .and_then(|author| author.get("name"))
                .and_then(Value::as_str)
                .unwrap_or_default();
            out.push_str(&format!("- {} {message} ({author})\n", &sha[..sha.len().min(12)]));
        }
    }
    if !detail.reviews.is_empty() {
        out.push_str("\n## Reviews\n");
        for review in &detail.reviews {
            let body = text_of(review, "body");
            let when = text_of(review, "submitted_at");
            out.push_str(&format!(
                "\n### @{} · {}{}\n",
                user_of(review, "user"),
                text_of(review, "state").to_lowercase().replace('_', " "),
                if when.is_empty() {
                    String::new()
                } else {
                    format!(" · {when}")
                }
            ));
            if !body.trim().is_empty() {
                out.push_str(&format!("\n{}\n", clip(body.trim(), MAX_COMMENT_CHARS)));
            }
        }
    }
    if !detail.review_comments.is_empty() {
        out.push_str("\n## Review comments\n");
        for comment in &detail.review_comments {
            let line = comment
                .get("line")
                .or_else(|| comment.get("original_line"))
                .and_then(Value::as_i64)
                .map(|line| format!(":{line}"))
                .unwrap_or_default();
            out.push_str(&format!(
                "\n### @{} on {}{line} · {}\n\n{}\n",
                user_of(comment, "user"),
                text_of(comment, "path"),
                text_of(comment, "created_at"),
                clip(text_of(comment, "body").trim(), MAX_COMMENT_CHARS)
            ));
        }
    }
    if !detail.comments.is_empty() {
        out.push_str("\n## Discussion\n");
        for comment in &detail.comments {
            out.push_str(&format!(
                "\n### @{} · {}\n\n{}\n",
                user_of(comment, "user"),
                text_of(comment, "created_at"),
                clip(text_of(comment, "body").trim(), MAX_COMMENT_CHARS)
            ));
        }
    }
    out.push_str(&changed_lines(&detail.files));
    out
}

impl RepoMemoCore {
    async fn github_for(&self, source_id: Option<&str>, target: &TrackerTarget) -> Result<GitHub> {
        self.remote_git_policy.check_api_host(&target.host, target.port)?;
        let token = match source_id {
            Some(id) => self
                .storage
                .open_repo_credential(id)
                .await?
                .filter(|secret| secret.kind == "token")
                .map(|secret| secret.expose().to_owned()),
            None => None,
        };
        let mut client = GitHub::new(&target.api_base, token)?;
        client.gitlab = target.provider == "gitlab";
        client.jira = target.provider == "jira";
        Ok(client)
    }

    /// Looks at a tracker link before it is connected, with the token that
    /// would be used. Nothing is stored. `provider` is `github` or `gitlab`;
    /// without it a host with `gitlab` in its name is GitLab and any other is
    /// GitHub.
    pub async fn check_tracker_link(
        &self,
        workspace_id: &str,
        link: &str,
        provider: Option<&str>,
        token: Option<&str>,
    ) -> Result<ConnectorAccessCheck> {
        if !self.storage.workspace_exists(workspace_id).await? {
            repomemo_domain::bail_not_found!("Workspace was not found.");
        }
        let target = parse_tracker_link(link, provider)?;
        if target.provider == "gitlab" {
            return self.check_gitlab(workspace_id, &target, token).await;
        }
        if target.provider == "jira" {
            return self.check_jira(workspace_id, &target, token).await;
        }
        let mut client = self.github_for(None, &target).await?;
        client.token = token
            .map(str::trim)
            .filter(|token| !token.is_empty())
            .map(str::to_owned);
        let (repository, _) = client
            .get(&format!("{}/repos/{}/{}", client.api_base, target.owner, target.repo))
            .await?;
        let already_connected = self
            .storage
            .list_sources_of_type(Some(workspace_id), repomemo_domain::SourceType::Connector)
            .await?
            .iter()
            .any(|source| source.root_uri.as_deref() == Some(target.location.as_str()));
        let name = text_of(&repository, "full_name");
        let private = repository.get("private").and_then(Value::as_bool).unwrap_or(false);
        // GitHub shows every issue of a repository to everyone who can read
        // the repository, so there is no item-level restriction to refuse.
        let preview = self
            .connector_preview(workspace_id, "github", &name, private, None)
            .await?;
        Ok(ConnectorAccessCheck {
            provider: "github".to_owned(),
            name,
            location: target.location,
            open_issues: repository.get("open_issues_count").and_then(Value::as_i64).unwrap_or(0),
            private,
            already_connected,
            preview,
        })
    }

    /// What an import would copy and to whom, built from facts the server
    /// already holds: it never carries a token. A partition with item-level
    /// restrictions is refused, because the copy would show every member what
    /// the tracker hides from some of them (V0.8.1).
    pub(crate) async fn connector_preview(
        &self,
        workspace_id: &str,
        provider: &str,
        partition: &str,
        private: bool,
        refusal: Option<String>,
    ) -> Result<ConnectorPreview> {
        let members = self.storage.list_workspace_members(workspace_id).await?.len() as i64;
        let workspace = self
            .storage
            .workspace_names()
            .await?
            .remove(workspace_id)
            .unwrap_or_else(|| "this workspace".to_owned());
        let (items, discussion) = if provider == "jira" {
            (
                "Issues: summary, status, type, priority, reporter, assignee, labels, link and description",
                "The first 100 comments of each issue",
            )
        } else if provider == "gitlab" {
            (
                "Issues and merge requests: title, state, author, labels, assignees, link and description",
                "The discussion, commits, approvals and review comments of each merge request",
            )
        } else {
            (
                "Issues and pull requests: title, state, author, labels, assignees, link and description",
                "The discussion, commits, reviews and review comments of each pull request",
            )
        };
        let audience = format!(
            "Everyone who can read {workspace} ({members} {}) can read the copy{}",
            if members == 1 { "person" } else { "people" },
            if private {
                ", although the source itself is private"
            } else {
                ""
            }
        );
        Ok(ConnectorPreview {
            partition: partition.to_owned(),
            copies: vec![items.to_owned(), discussion.to_owned()],
            not_copied: vec![
                "The access token, which is stored sealed and never shown".to_owned(),
                "Code, wikis, attachments and anything that is not an issue or a request".to_owned(),
                "Anything in the tracker: nothing is ever written back".to_owned(),
            ],
            audience,
            audience_members: members,
            sharing: if refusal.is_some() { "refused" } else { "uniform" }.to_owned(),
            refusal,
        })
    }

    /// Connects a repository's (or project's) issues and pull requests to a
    /// workspace. Nothing is read until a sync runs. `approved_by` is the
    /// administrator who approves sharing the copy with the whole workspace;
    /// without one nothing is connected.
    pub async fn connect_tracker(
        &self,
        workspace_id: &str,
        link: &str,
        provider: Option<&str>,
        name: Option<String>,
        token: Option<String>,
        approved_by: Option<&str>,
    ) -> Result<ConnectorSource> {
        let check = self
            .check_tracker_link(workspace_id, link, provider, token.as_deref())
            .await?;
        // A partition that cannot share one audience is never imported, and
        // sharing is never assumed: an administrator says it in the request.
        if let Some(reason) = check.preview.refusal.as_deref() {
            repomemo_domain::bail_conflict!("{reason}");
        }
        let Some(actor_user_id) = approved_by else {
            repomemo_domain::bail_invalid!(
                "Approve sharing first: {}. Check the address to see what is copied.",
                check.preview.audience
            );
        };
        let target = parse_tracker_link(link, provider)?;
        let name = name
            .map(|value| value.trim().to_owned())
            .filter(|value| !value.is_empty())
            .unwrap_or_else(|| format!("{} issues", check.name));
        let metadata = ConnectorMetadata {
            provider: target.provider.clone(),
            api_base: target.api_base.clone(),
            owner: target.owner.clone(),
            repo: target.repo.clone(),
            sharing_approved_by: Some(actor_user_id.to_owned()),
            sharing_approved_at: Some(chrono::Utc::now().to_rfc3339()),
            ..Default::default()
        };
        let source = self
            .storage
            .create_connector_source(workspace_id, &name, &target.location, &metadata.to_value())
            .await?;
        if let Some(token) = token.as_deref().map(str::trim).filter(|token| !token.is_empty()) {
            if let Err(error) = self
                .storage
                .set_repo_credential(&source.id, "token", None, token, Some(actor_user_id))
                .await
            {
                let _ = self.storage.delete_source(&source.id).await;
                return Err(error);
            }
        }
        self.connector_source(&source.id).await
    }

    pub async fn connector_source(&self, source_id: &str) -> Result<ConnectorSource> {
        let source = self.connector_source_row(source_id).await?;
        self.build_connector(source).await
    }

    pub async fn list_connectors(&self, workspace_id: &str) -> Result<Vec<ConnectorSource>> {
        let mut connectors = Vec::new();
        for source in self
            .storage
            .list_sources_of_type(Some(workspace_id), repomemo_domain::SourceType::Connector)
            .await?
        {
            connectors.push(self.build_connector(source).await?);
        }
        Ok(connectors)
    }

    pub async fn list_all_connector_ids(&self) -> Result<Vec<String>> {
        Ok(self
            .storage
            .list_sources_of_type(None, repomemo_domain::SourceType::Connector)
            .await?
            .into_iter()
            .map(|source| source.id)
            .collect())
    }

    async fn connector_source_row(&self, source_id: &str) -> Result<Source> {
        let source = self.storage.get_source(source_id).await?;
        if !matches!(source.source_type, repomemo_domain::SourceType::Connector) {
            repomemo_domain::bail_not_found!("Connector was not found.");
        }
        Ok(source)
    }

    async fn build_connector(&self, source: Source) -> Result<ConnectorSource> {
        let metadata = ConnectorMetadata::of(&source);
        let (open_items, closed_items) = self.storage.connector_item_counts(&source.id).await?;
        let active_job = self
            .storage
            .latest_source_job(&source.id, CONNECTOR_SYNC_JOB_KIND)
            .await?
            .filter(|job| job.status == "running");
        let quarantine = self
            .storage
            .connector_quarantine(&source.id)
            .await?
            .map(|held| ConnectorQuarantine {
                reason: held.reason,
                detail: held.detail,
                items: held.items,
                since: held.quarantined_at,
            });
        let health = connector_health(
            &metadata,
            &source.status,
            open_items + closed_items,
            quarantine.is_some(),
            active_job.is_some(),
            chrono::Utc::now(),
        );
        let has_credential = self.storage.repo_credential_info(&source.id).await?.is_some();
        let webhook = self.storage.repo_webhook_info(&source.id).await.ok().flatten();
        Ok(ConnectorSource {
            id: source.id,
            workspace_id: source.workspace_id,
            name: source.name,
            provider: metadata.provider,
            location: source.root_uri.unwrap_or_default(),
            status: source.status,
            last_synced_at: metadata.last_synced_at,
            last_error: metadata.last_error,
            last_report: metadata.last_report,
            open_items,
            closed_items,
            has_credential,
            active_job,
            has_webhook: webhook.is_some(),
            webhook_last_received_at: webhook.and_then(|webhook| webhook.last_received_at),
            paused_reason: metadata.paused.as_ref().map(|paused| paused.reason.clone()),
            paused_until: metadata.paused.as_ref().and_then(|paused| paused.until.clone()),
            sharing_approved_by: metadata.sharing_approved_by,
            sharing_approved_at: metadata.sharing_approved_at,
            quarantine: quarantine.clone(),
            health,
            created_at: source.created_at,
        })
    }

    /// Replaces the token of a connector. It has to work before it replaces
    /// the old one.
    pub async fn set_connector_token(&self, source_id: &str, token: &str, actor_user_id: Option<&str>) -> Result<()> {
        let source = self.connector_source_row(source_id).await?;
        let metadata = ConnectorMetadata::of(&source);
        let target = target_of(&metadata.provider, source.root_uri.as_deref().unwrap_or_default())?;
        let mut client = self.github_for(None, &target).await?;
        client.token = Some(token.trim().to_owned());
        client.get(&project_url(&target)).await?;
        // The approval of sharing was given for what the first token could see. A token that sees more (confidential
        // issues, restricted issues) is refused the same way a new connection would be (V0.8.15).
        let check = self
            .check_tracker_link(
                &source.workspace_id,
                source.root_uri.as_deref().unwrap_or_default(),
                Some(&metadata.provider),
                Some(token),
            )
            .await?;
        if let Some(reason) = check.preview.refusal {
            repomemo_domain::bail_conflict!("This token cannot replace the current one. {reason}");
        }
        self.storage
            .set_repo_credential(source_id, "token", None, token, actor_user_id)
            .await?;
        // A connector that was waiting for a token is ready to try again.
        let mut metadata = ConnectorMetadata::of(&source);
        if metadata.paused.take().is_some() || source.status == "error" {
            metadata.last_error = None;
            let status = if metadata.last_synced_at.is_some() {
                "ready"
            } else {
                "pending"
            };
            self.storage
                .update_source(source_id, &source.name, status, &metadata.to_value(), false)
                .await?;
        }
        Ok(())
    }

    pub async fn remove_connector(&self, source_id: &str) -> Result<()> {
        self.connector_source_row(source_id).await?;
        self.storage.delete_source(source_id).await
    }

    /// Records a queued sync. Run it with [`RepoMemoCore::run_connector_sync`].
    pub async fn begin_connector_sync(&self, source_id: &str) -> Result<IndexingJobStatus> {
        let source = self.connector_source_row(source_id).await?;
        let job = self
            .storage
            .create_job(
                &source.workspace_id,
                Some(source_id),
                CONNECTOR_SYNC_JOB_KIND,
                "queued",
                None,
            )
            .await?;
        self.storage.set_source_status(source_id, "syncing").await?;
        Ok(job)
    }

    /// Reads what changed in the tracker since the last sync, stores it and
    /// indexes it, reporting progress on `job_id`.
    pub async fn run_connector_sync(&self, source_id: &str, job_id: &str) -> Result<ConnectorSyncReport> {
        match self.sync_connector(source_id, job_id).await {
            Ok(report) => {
                self.storage
                    .update_indexing_job(job_id, "completed", "synced", 0, None)
                    .await?;
                Ok(report)
            }
            Err(error) => {
                let message = repomemo_domain::classify(&error)
                    .map(|(_, message)| message.to_owned())
                    .unwrap_or_else(|| format!("{error:#}"));
                let pause = error.downcast_ref::<Pause>().copied();
                let denial = error.downcast_ref::<Denial>().copied();
                if let Ok(source) = self.storage.get_source(source_id).await {
                    let mut metadata = ConnectorMetadata::of(&source);
                    metadata.last_error = Some(message.clone());
                    // A denial is checked once more before the evidence is held
                    // back: one refused answer is not a loss of access.
                    let lost = match denial {
                        Some(denial) => self.confirm_access_loss(&source, denial).await,
                        None => None,
                    };
                    if let Some(denial) = lost {
                        let _ = self
                            .storage
                            .quarantine_connector(source_id, denial.reason(), &message)
                            .await;
                    }
                    // A tracker that asked for a pause is not a failure to
                    // look at: the connector waits, and says why.
                    let status = match pause {
                        Some(pause) => {
                            metadata.paused = Some(PausedInfo {
                                reason: message.clone(),
                                until: match pause {
                                    Pause::RateLimited { seconds } => Some(
                                        (chrono::Utc::now() + chrono::Duration::seconds(seconds as i64)).to_rfc3339(),
                                    ),
                                    Pause::TokenRefused => None,
                                },
                            });
                            "paused"
                        }
                        None => "error",
                    };
                    let status = if lost.is_some() { "quarantined" } else { status };
                    let _ = self
                        .storage
                        .update_source(source_id, &source.name, status, &metadata.to_value(), false)
                        .await;
                }
                let _ = self
                    .storage
                    .update_indexing_job(job_id, "failed", "failed", 0, Some(&message))
                    .await;
                Err(error)
            }
        }
    }

    /// Asks the tracker for the partition once more, with the stored token. The
    /// loss is confirmed only when this answer is a denial too; a partition that
    /// answers is a transient refusal and nothing is held back.
    async fn confirm_access_loss(&self, source: &Source, first: Denial) -> Option<Denial> {
        let metadata = ConnectorMetadata::of(source);
        let location = source.root_uri.as_deref().unwrap_or_default();
        let target = target_of(&metadata.provider, location).ok()?;
        let client = self.github_for(Some(&source.id), &target).await.ok()?;
        match client.get(&project_url(&target)).await {
            Ok(_) => None,
            Err(error) => {
                error
                    .downcast_ref::<Denial>()
                    .map(|second| if first == Denial::Unauthorized { first } else { *second })
            }
        }
    }

    /// Ends a quarantine after the access is back: the partition is read with
    /// the stored token first, and a denial keeps the evidence held back.
    pub async fn release_connector_quarantine(&self, source_id: &str) -> Result<ConnectorSource> {
        let source = self.connector_source_row(source_id).await?;
        if self.storage.connector_quarantine(source_id).await?.is_none() {
            repomemo_domain::bail_conflict!("This connector is not in quarantine.");
        }
        let metadata = ConnectorMetadata::of(&source);
        let location = source.root_uri.as_deref().unwrap_or_default();
        let target = target_of(&metadata.provider, location)?;
        let client = self.github_for(Some(source_id), &target).await?;
        if let Err(error) = client.get(&project_url(&target)).await {
            if error.downcast_ref::<Denial>().is_some() {
                repomemo_domain::bail_conflict!(
                    "Access to the source is still denied, so its evidence stays held back. Replace the token or restore the access first."
                );
            }
            return Err(error);
        }
        self.storage.release_connector_quarantine(source_id).await?;
        let mut metadata = metadata;
        metadata.last_error = None;
        metadata.paused = None;
        let status = if metadata.last_synced_at.is_some() {
            "ready"
        } else {
            "pending"
        };
        self.storage
            .update_source(source_id, &source.name, status, &metadata.to_value(), false)
            .await?;
        self.connector_source(source_id).await
    }

    async fn sync_connector(&self, source_id: &str, job_id: &str) -> Result<ConnectorSyncReport> {
        let source = self.connector_source_row(source_id).await?;
        let mut metadata = ConnectorMetadata::of(&source);
        if metadata.provider == "jira" {
            return self.sync_jira(&source, metadata, job_id).await;
        }
        if metadata.provider == "gitlab" {
            return self.sync_gitlab(&source, metadata, job_id).await;
        }
        let target = parse_github_link(source.root_uri.as_deref().unwrap_or_default())?;
        let client = self.github_for(Some(source_id), &target).await?;
        self.storage
            .update_indexing_job(job_id, "running", "reading_tracker", 0, None)
            .await?;

        let mut report = ConnectorSyncReport::default();
        let mut url = {
            let mut url = format!(
                "{}/repos/{}/{}/issues?state=all&sort=updated&direction=asc&per_page={PER_PAGE}",
                client.api_base, target.owner, target.repo
            );
            if let Some(since) = &metadata.cursor {
                url.push_str(&format!("&since={}", since.replace('+', "%2B")));
            }
            Some(url)
        };
        let mut pages = 0;
        'pages: while let Some(page_url) = url.take() {
            if pages >= MAX_PAGES_PER_SYNC {
                report.more_to_fetch = true;
                break;
            }
            pages += 1;
            let (page, next) = client.get(&page_url).await?;
            for issue in page.as_array().cloned().unwrap_or_default() {
                // A pull request costs several requests: stop before the
                // allowance goes, and resume from the cursor next time.
                if client.calls() >= MAX_REQUESTS_PER_SYNC {
                    report.more_to_fetch = true;
                    break 'pages;
                }
                // The issues feed also lists pull requests, with the same
                // number space.
                let is_pull = issue.get("pull_request").is_some();
                report.items_seen += 1;
                let number = issue.get("number").and_then(Value::as_i64).unwrap_or(0);
                let updated = text_of(&issue, "updated_at");
                let (content, state, artifact_type, kind, path, origin, commits, review) = if is_pull {
                    report.pull_requests_seen += 1;
                    let detail = self.github_pull(&client, &target, number, &issue).await?;
                    let state = if detail.merged() {
                        "merged".to_owned()
                    } else if text_of(&issue, "state") == "closed" {
                        "closed".to_owned()
                    } else {
                        "open".to_owned()
                    };
                    (
                        render_pull(&target.owner, &target.repo, &issue, &detail),
                        state,
                        ArtifactType::Pr,
                        "pull_request",
                        format!("pulls/{number}"),
                        "github_pull_request",
                        detail.commit_ids(),
                        detail.review_outcome(),
                    )
                } else {
                    let comments = if issue.get("comments").and_then(Value::as_i64).unwrap_or(0) > 0 {
                        self.github_comments(&client, &target, number).await?
                    } else {
                        Vec::new()
                    };
                    let state = if text_of(&issue, "state") == "closed" {
                        "closed"
                    } else {
                        "open"
                    };
                    (
                        render_issue(&target.owner, &target.repo, &issue, &comments),
                        state.to_owned(),
                        ArtifactType::Issue,
                        "issue",
                        format!("issues/{number}"),
                        "github_issue",
                        Vec::new(),
                        ReviewOutcome::default(),
                    )
                };
                let content = content.into_bytes();
                let content_hash = StorageEngine::content_hash(&content);
                self.storage
                    .store_blob(&content_hash, &content, Some("text/markdown"))
                    .await?;
                let item = ConnectorItemWrite {
                    external_id: format!("{}:{number}", if is_pull { "pr" } else { "issue" }),
                    kind: kind.to_owned(),
                    artifact_type,
                    title: format!("#{number} {}", text_of(&issue, "title")),
                    path,
                    content_hash,
                    size_bytes: content.len() as i64,
                    state: state.clone(),
                    remote_updated_at: updated.clone(),
                    metadata: json!({
                        "origin": origin,
                        "provider": "github",
                        "repository": format!("{}/{}", target.owner, target.repo),
                        "number": number,
                        "url": text_of(&issue, "html_url"),
                        "state": state,
                        "author": user_of(&issue, "user"),
                        "opened_at": text_of(&issue, "created_at"),
                        "closed_at": issue.get("closed_at").cloned().unwrap_or(Value::Null),
                        "remote_updated_at": updated,
                        "commits": commits,
                        "approved_by": review.approved_by,
                        "changes_requested_by": review.changes_requested_by,
                    }),
                };
                let (_, outcome) = self
                    .storage
                    .write_connector_item(&source.workspace_id, source_id, &item)
                    .await?;
                match outcome {
                    ConnectorItemOutcome::Added => report.added += 1,
                    ConnectorItemOutcome::Updated => report.updated += 1,
                    ConnectorItemOutcome::Unchanged => report.unchanged += 1,
                }
                if !updated.is_empty() {
                    metadata.cursor = Some(updated);
                }
            }
            url = next;
            // The page is stored: an interruption resumes after it.
            self.checkpoint_connector(&source, &metadata).await?;
        }
        // Only a sync that read everything can tell what is gone.
        if !report.more_to_fetch {
            let all = format!(
                "{}/repos/{}/{}/issues?state=all&per_page={PER_PAGE}",
                client.api_base, target.owner, target.repo
            );
            self.reconcile_numbered(&source, &client, all, "number", &mut report)
                .await?;
        }

        self.finish_connector_sync(&source, metadata, report, job_id).await
    }

    /// Takes out of the evidence the issues a tracker no longer lists. `visible` must be the whole list: one that would
    /// remove every issue kept is not trusted (the access check handles a lost project).
    async fn remove_unlisted(
        &self,
        source: &Source,
        visible: &std::collections::HashSet<String>,
        report: &mut ConnectorSyncReport,
    ) -> Result<()> {
        let stored = self
            .storage
            .connector_external_ids(&source.id)
            .await?
            .into_iter()
            .filter(|id| id.starts_with("issue:"))
            .collect::<Vec<_>>();
        let gone = stored.iter().filter(|id| !visible.contains(*id)).collect::<Vec<_>>();
        if gone.is_empty() {
            return Ok(());
        }
        if gone.len() == stored.len() {
            tracing::warn!(connector = %source.name, "The tracker listed none of the stored issues; nothing was removed");
            return Ok(());
        }
        for id in gone {
            if self.storage.remove_connector_item(&source.id, id).await? {
                report.removed += 1;
            }
        }
        Ok(())
    }

    /// Lists every issue of a GitHub or GitLab project by its `number_key`, to find those deleted or moved away
    /// (V0.14.138). shortcut: a project of more than 3,000 issues is too long to list in one sync and removes nothing;
    /// spread the listing over syncs when one needs it.
    async fn reconcile_numbered(
        &self,
        source: &Source,
        client: &GitHub,
        first: String,
        number_key: &str,
        report: &mut ConnectorSyncReport,
    ) -> Result<()> {
        let mut visible = std::collections::HashSet::new();
        let mut url = Some(first);
        for _ in 0..MAX_PAGES_PER_SYNC {
            let Some(page_url) = url.take() else { break };
            let (page, next) = client.get(&page_url).await?;
            for issue in page.as_array().into_iter().flatten() {
                // A confidential issue is not evidence (V0.8.15).
                if !issue.get("confidential").and_then(Value::as_bool).unwrap_or(false) {
                    let number = issue.get(number_key).and_then(Value::as_i64).unwrap_or(0);
                    visible.insert(format!("issue:{number}"));
                }
            }
            url = next;
        }
        if url.is_some() {
            return Ok(());
        }
        self.remove_unlisted(source, &visible, report).await
    }

    /// Saves the cursor once a page of items is stored, so a sync that is
    /// interrupted (a failure, a restart) resumes after that page and not from
    /// the start. Items already stored are found unchanged, never twice.
    async fn checkpoint_connector(&self, source: &Source, metadata: &ConnectorMetadata) -> Result<()> {
        self.storage
            .update_source(&source.id, &source.name, "syncing", &metadata.to_value(), false)
            .await?;
        Ok(())
    }

    /// Indexes what a sync stored, in the same job like a repository's files,
    /// and records the outcome on the source.
    async fn finish_connector_sync(
        &self,
        source: &Source,
        mut metadata: ConnectorMetadata,
        mut report: ConnectorSyncReport,
        job_id: &str,
    ) -> Result<ConnectorSyncReport> {
        let source_id = source.id.as_str();
        // What the items name (files, symbols, commits), so a file's page can
        // list the items that mention it.
        if report.added + report.updated > 0 {
            if let Err(error) = self.refresh_workspace_mentions(&source.workspace_id).await {
                tracing::warn!(connector = %source.name, error = %format!("{error:#}"), "Mentions could not be refreshed");
            }
        }
        self.keep_current_readings().await?;
        let pending = self
            .storage
            .list_connector_artifacts_needing_index(source_id, INDEXER_VERSION)
            .await?;
        self.storage
            .set_job_progress_total(job_id, pending.len() as i64)
            .await?;
        self.storage
            .update_indexing_job(job_id, "running", "indexing", 0, None)
            .await?;
        for (position, artifact) in pending.iter().enumerate() {
            match self.index_artifact_inner(artifact).await {
                Ok(_) => {
                    let _ = self.storage.clear_index_failure(&artifact.id).await;
                    report.indexed += 1;
                }
                Err(error) => {
                    self.storage
                        .record_index_failure(&artifact.id, &format!("{error:#}"), 1)
                        .await?;
                    report.index_failed += 1;
                }
            }
            if position % 20 == 19 {
                self.storage
                    .update_indexing_job(job_id, "running", "indexing", (position + 1) as i64, None)
                    .await?;
            }
        }

        metadata.last_report = Some(report.clone());
        metadata.last_error = None;
        metadata.paused = None;
        metadata.last_synced_at = Some(chrono::Utc::now().to_rfc3339());
        if !report.more_to_fetch && report.index_failed == 0 {
            metadata.last_complete_at = metadata.last_synced_at.clone();
        }
        self.storage
            .update_source(source_id, &source.name, "ready", &metadata.to_value(), true)
            .await?;
        Ok(report)
    }

    async fn github_comments(&self, client: &GitHub, target: &TrackerTarget, number: i64) -> Result<Vec<Value>> {
        self.github_list(
            client,
            format!(
                "{}/repos/{}/{}/issues/{number}/comments?per_page={PER_PAGE}",
                client.api_base, target.owner, target.repo
            ),
            MAX_COMMENT_PAGES,
        )
        .await
    }

    /// Up to `max_pages` pages of one list, as one list.
    async fn github_list(&self, client: &GitHub, first: String, max_pages: usize) -> Result<Vec<Value>> {
        let mut items = Vec::new();
        let mut url = Some(first);
        let mut pages = 0;
        while let Some(page_url) = url.take() {
            if pages >= max_pages {
                break;
            }
            pages += 1;
            let (page, next) = client.get(&page_url).await?;
            items.extend(page.as_array().cloned().unwrap_or_default());
            url = next;
        }
        Ok(items)
    }

    /// A pull request's own record, commits, reviews, inline review comments
    /// and conversation.
    async fn github_pull(
        &self,
        client: &GitHub,
        target: &TrackerTarget,
        number: i64,
        _issue: &Value,
    ) -> Result<PullDetail> {
        let base = format!("{}/repos/{}/{}", client.api_base, target.owner, target.repo);
        let (pull, _) = client.get(&format!("{base}/pulls/{number}")).await?;
        let commit_pages = MAX_PULL_COMMITS.div_ceil(PER_PAGE);
        let commits = self
            .github_list(
                client,
                format!("{base}/pulls/{number}/commits?per_page={PER_PAGE}"),
                commit_pages,
            )
            .await?;
        let reviews = self
            .github_list(
                client,
                format!("{base}/pulls/{number}/reviews?per_page={PER_PAGE}"),
                MAX_COMMENT_PAGES,
            )
            .await?;
        let review_comments = self
            .github_list(
                client,
                format!("{base}/pulls/{number}/comments?per_page={PER_PAGE}"),
                MAX_COMMENT_PAGES,
            )
            .await?;
        let comments = self.github_comments(client, target, number).await?;
        let merged = pull.get("merged_at").is_some_and(|value| !value.is_null());
        let files = if merged {
            // The changes are a help: a refusal here must not stop the sync.
            self.github_list(
                client,
                format!("{base}/pulls/{number}/files?per_page={PER_PAGE}"),
                MAX_COMMENT_PAGES,
            )
            .await
            .unwrap_or_default()
        } else {
            Vec::new()
        };
        Ok(PullDetail {
            files,
            pull,
            commits: commits.into_iter().take(MAX_PULL_COMMITS).collect(),
            reviews,
            review_comments,
            comments,
        })
    }
}

/// Whether `url` is inside the API at `base`: the same scheme, host and port, no name or password of its own, and a
/// path under the base's. Compared as addresses, not as text: `https://api.github.com.example.net` begins with
/// `https://api.github.com` and is somewhere else (V0.11.244).
fn inside_api(url: &str, base: &str) -> bool {
    let (Ok(url), Ok(base)) = (reqwest::Url::parse(url), reqwest::Url::parse(base)) else {
        return false;
    };
    let root = base.path().trim_end_matches('/');
    url.origin() == base.origin()
        && url.username().is_empty()
        && url.password().is_none()
        && (url.path() == root || url.path().starts_with(&format!("{root}/")))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_next_page_is_followed_only_inside_the_trackers_own_api() {
        let base = "https://api.github.com";
        assert!(inside_api("https://api.github.com/repos/a/b/issues?page=2", base));
        assert!(inside_api("https://api.github.com:443/repos", base));
        for elsewhere in [
            "https://api.github.com.example.net/repos",
            "https://api.github.com@example.net/repos",
            "https://user:pass@api.github.com/repos",
            "http://api.github.com/repos",
            "https://api.github.com:8443/repos",
            "not an address",
        ] {
            assert!(!inside_api(elsewhere, base), "{elsewhere}");
        }
        let nested = "https://git.example.com/api/v4";
        assert!(inside_api("https://git.example.com/api/v4/projects?page=2", nested));
        assert!(!inside_api("https://git.example.com/api/v4x/projects", nested));
        assert!(!inside_api("https://git.example.com/other", nested));
        assert!(!inside_api("https://git.example.com/api/v4/../../other", nested));
    }

    #[test]
    fn links_name_the_api_and_the_repository() {
        let github = parse_github_link("https://github.com/acme/app.git/").unwrap();
        assert_eq!(github.api_base, "https://api.github.com");
        assert_eq!((github.owner.as_str(), github.repo.as_str()), ("acme", "app"));
        assert_eq!(github.location, "https://github.com/acme/app");
        assert_eq!(github.host, "api.github.com");

        let enterprise = parse_github_link("https://ghe.corp.example:8443/team/svc").unwrap();
        assert_eq!(enterprise.api_base, "https://ghe.corp.example:8443/api/v3");
        assert_eq!(
            (enterprise.host.as_str(), enterprise.port),
            ("ghe.corp.example", Some(8443))
        );

        let local = parse_github_link("http://127.0.0.1:9999/o/r").unwrap();
        assert_eq!(local.api_base, "http://127.0.0.1:9999/api/v3");

        for refused in [
            "",
            "github.com/acme/app",
            "http://github.com/acme/app",
            "ftp://github.com/acme/app",
            "https://github.com/acme",
            "https://github.com/acme/app/issues",
            "https://user@github.com/acme/app",
            "https://github.com/acme/app?x=1",
            "https://github.com/../app",
        ] {
            assert!(parse_github_link(refused).is_err(), "{refused:?}");
        }
    }

    #[test]
    fn an_issue_becomes_markdown_with_its_discussion() {
        let issue = json!({
            "number": 7, "title": "Refunds double post", "state": "closed",
            "user": {"login": "ana"}, "created_at": "2026-01-02T03:04:05Z", "closed_at": "2026-01-09T00:00:00Z",
            "html_url": "https://github.com/acme/app/issues/7", "body": "Seen on staging.",
            "labels": [{"name": "bug"}, {"name": "payments"}], "assignees": [{"login": "bo"}]
        });
        let comments =
            vec![json!({"user": {"login": "bo"}, "created_at": "2026-01-03T00:00:00Z", "body": "Fixed in #8."})];
        let text = render_issue("acme", "app", &issue, &comments);
        assert!(text.starts_with("# Refunds double post\n"));
        assert!(text.contains("Issue #7 in acme/app · closed · opened by @ana"));
        assert!(text.contains("Labels: bug, payments"));
        assert!(text.contains("Assignees: @bo"));
        assert!(text.contains("Seen on staging."));
        assert!(text.contains("## Discussion"));
        assert!(text.contains("### @bo · 2026-01-03T00:00:00Z\n\nFixed in #8."));
    }

    #[test]
    fn a_pull_request_becomes_markdown_with_its_commits_and_reviews() {
        let issue = json!({
            "number": 8, "title": "Fix double posting", "state": "closed", "user": {"login": "bo"},
            "created_at": "2026-01-05T00:00:00Z", "html_url": "https://github.com/acme/app/pull/8",
            "body": "Posts once per refund."
        });
        let detail = PullDetail {
            pull: json!({"merged": true, "merged_at": "2026-01-07T00:00:00Z", "base": {"ref": "main"},
                         "head": {"ref": "fix-double"}, "commits": 2, "changed_files": 3, "additions": 40, "deletions": 5}),
            commits: vec![
                json!({"sha": "0123456789abcdef0123456789abcdef01234567", "commit": {"message": "Guard the ledger\n\nlong", "author": {"name": "Bo"}}}),
            ],
            files: vec![json!({"filename": "ledger.rs", "patch": "@@ -1 +1 @@\n-old()\n+guard()"})],
            reviews: vec![
                json!({"user": {"login": "ana"}, "state": "CHANGES_REQUESTED", "submitted_at": "2026-01-06T00:00:00Z", "body": "Add a test."}),
            ],
            review_comments: vec![
                json!({"user": {"login": "ana"}, "path": "src/ledger.rs", "line": 42, "created_at": "2026-01-06T00:00:00Z", "body": "Why twice?"}),
            ],
            comments: vec![json!({"user": {"login": "bo"}, "created_at": "2026-01-06T01:00:00Z", "body": "Done."})],
        };
        assert!(detail.merged());
        assert!(
            render_pull("acme", "app", &json!({}), &detail).contains("### ledger.rs\n\n~~~~~~diff\n-old()\n+guard()")
        );
        assert_eq!(
            detail.commit_ids(),
            vec!["0123456789abcdef0123456789abcdef01234567".to_owned()]
        );
        let text = render_pull("acme", "app", &issue, &detail);
        assert!(text.contains("Pull request #8 in acme/app · merged · opened by @bo"));
        assert!(text.contains("main ← fix-double · merged 2026-01-07T00:00:00Z"));
        assert!(text.contains("2 commits · 3 files changed · +40 −5"));
        assert!(text.contains("- 0123456789ab Guard the ledger (Bo)"));
        assert!(text.contains("### @ana · changes requested · 2026-01-06T00:00:00Z\n\nAdd a test."));
        assert!(text.contains("### @ana on src/ledger.rs:42"));
        assert!(text.contains("## Discussion"));
        assert!(text.contains("\nReview: changes requested by @ana\n"));
    }

    #[test]
    fn approvals_are_each_reviewers_latest_word() {
        let review =
            |who: &str, state: &str| json!({"user": {"login": who}, "state": state, "submitted_at": "", "body": ""});
        let detail = |reviews: Vec<Value>| PullDetail {
            pull: json!({}),
            commits: Vec::new(),
            reviews,
            review_comments: Vec::new(),
            comments: Vec::new(),
            files: Vec::new(),
        };
        // Ana asked for changes, then approved; Bo approved and later asked for changes; Cy only commented;
        // Di approved and the review was dismissed.
        let outcome = detail(vec![
            review("ana", "CHANGES_REQUESTED"),
            review("bo", "APPROVED"),
            review("cy", "COMMENTED"),
            review("ana", "APPROVED"),
            review("di", "APPROVED"),
            review("bo", "CHANGES_REQUESTED"),
            review("di", "DISMISSED"),
            review("ana", "COMMENTED"),
        ])
        .review_outcome();
        assert_eq!(outcome.approved_by, vec!["ana".to_owned()]);
        assert_eq!(outcome.changes_requested_by, vec!["bo".to_owned()]);
        assert_eq!(
            outcome.line().as_deref(),
            Some("Review: approved by @ana · changes requested by @bo")
        );
        let nobody = detail(vec![review("cy", "COMMENTED"), review("cy", "PENDING")]).review_outcome();
        assert_eq!(nobody, ReviewOutcome::default());
        assert_eq!(nobody.line(), None);
        let two = detail(vec![review("ana", "approved"), review("bo", "APPROVED")]).review_outcome();
        assert_eq!(two.line().as_deref(), Some("Review: approved by @ana, @bo"));
    }

    #[test]
    fn the_next_page_comes_from_the_link_header() {
        let header = "<https://api.github.com/x?page=2>; rel=\"next\", <https://api.github.com/x?page=9>; rel=\"last\"";
        assert_eq!(next_link(header).as_deref(), Some("https://api.github.com/x?page=2"));
        assert_eq!(next_link("<https://api.github.com/x?page=1>; rel=\"prev\""), None);
        assert_eq!(next_link(""), None);
    }

    fn at(text: &str) -> chrono::DateTime<chrono::Utc> {
        chrono::DateTime::parse_from_rfc3339(text)
            .unwrap()
            .with_timezone(&chrono::Utc)
    }

    fn synced(when: &str, report: ConnectorSyncReport) -> ConnectorMetadata {
        ConnectorMetadata {
            provider: "github".to_owned(),
            last_synced_at: Some(when.to_owned()),
            last_report: Some(report),
            ..Default::default()
        }
    }

    #[test]
    fn health_tells_complete_partial_stale_and_paused_apart() {
        let now = at("2026-11-18T12:00:00Z");
        let health = |metadata: &ConnectorMetadata, status: &str, quarantined: bool, syncing: bool| {
            connector_health(metadata, status, 10, quarantined, syncing, now).state
        };
        let done = synced("2026-11-18T11:00:00Z", ConnectorSyncReport::default());
        assert_eq!(health(&done, "ready", false, false), "complete");

        // Stopped at its limit, or items that could not be indexed: the copy is behind.
        let behind = synced(
            "2026-11-18T11:00:00Z",
            ConnectorSyncReport {
                more_to_fetch: true,
                ..Default::default()
            },
        );
        assert_eq!(health(&behind, "ready", false, false), "partial");
        let unindexed = synced(
            "2026-11-18T11:00:00Z",
            ConnectorSyncReport {
                index_failed: 2,
                ..Default::default()
            },
        );
        assert_eq!(health(&unindexed, "ready", false, false), "partial");

        // Silent for more than a day.
        let old = synced("2026-11-16T11:00:00Z", ConnectorSyncReport::default());
        assert_eq!(health(&old, "ready", false, false), "stale");

        // A tracker that asked to wait, a refusal that stopped the sync, a running sync, a first sync not made yet.
        let mut paused = done.clone();
        paused.paused = Some(PausedInfo {
            reason: "rate limit".to_owned(),
            until: None,
        });
        assert_eq!(health(&paused, "paused", false, false), "paused");
        assert_eq!(health(&done, "error", false, false), "failed");
        assert_eq!(health(&done, "syncing", false, true), "syncing");
        assert_eq!(
            health(&ConnectorMetadata::default(), "pending", false, false),
            "pending"
        );

        // A loss of access outranks everything else.
        assert_eq!(health(&paused, "paused", true, false), "quarantined");
    }

    #[test]
    fn health_explains_a_failure_and_the_way_out() {
        let now = at("2026-11-18T12:00:00Z");
        let mut metadata = synced("2026-11-18T11:00:00Z", ConnectorSyncReport::default());
        metadata.cursor = Some("2026-11-18T10:00:00Z".to_owned());
        metadata.last_error = Some("The tracker could not be reached: connection refused".to_owned());
        let failed = connector_health(&metadata, "error", 3, false, false, now);
        assert_eq!(failed.state, "failed");
        let problem = failed.problem.expect("a failure is explained");
        assert_eq!(problem.kind, "unreachable");
        assert!(problem.action.contains("Sync now"));
        assert_eq!(failed.resume_from.as_deref(), Some("2026-11-18T10:00:00Z"));
        assert_eq!(failed.items_kept, 3);
        assert!(failed.exclusions.iter().any(|line| line.contains("Attachments")));

        // An old error is not shown once the connector is healthy again.
        let healthy = connector_health(&metadata, "ready", 3, false, false, now);
        assert!(healthy.problem.is_none());

        for (message, kind) in [
            ("The tracker refused the token. Check that it is valid", "token"),
            (
                "The tracker's rate limit is reached. Syncing resumes in 5 minutes.",
                "rate_limit",
            ),
            (
                "The tracker does not know this repository, or the token cannot see it.",
                "not_found",
            ),
            (
                "The tracker refused the request: the token cannot read this repository's issues.",
                "forbidden",
            ),
            ("The tracker answered 500 Internal Server Error.", "other"),
        ] {
            assert_eq!(classify_problem(message).kind, kind, "{message}");
        }
    }
}
