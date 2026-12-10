//! Moving a workspace from this computer to a team server (V0.11.258). The shell does it, because the page may call the
//! server on this computer and no other: it signs in to the team server, writes the workspace's archive to disk, sends
//! it from there and follows the import. The archive is never held in memory, and what was typed to sign in is not kept.

use std::{
    path::{Path, PathBuf},
    sync::Mutex,
    time::Duration,
};

use serde::Serialize;
use serde_json::{json, Value};
use tauri::{AppHandle, Manager};
use tokio::io::AsyncWriteExt;

use crate::{config::ConfigState, connection, connection::Connection, local_server};

/// How often the team server is asked how far the import has got.
const POLL: Duration = Duration::from_millis(700);

/// The team server signed in to, while a move is under way.
#[derive(Default)]
pub struct Moving(Mutex<Option<Target>>);

#[derive(Clone)]
struct Target {
    origin: String,
    client: reqwest::Client,
    access_token: String,
    refresh_token: String,
}

#[derive(Serialize)]
pub struct Organization {
    id: String,
    name: String,
}

#[derive(Serialize)]
pub struct SignedIn {
    /// The account asks for the code of its authenticator app; sign in again with it.
    needs_code: bool,
    origin: String,
    organizations: Vec<Organization>,
}

/// A client for the team server, trusting what the window would: a private certificate authority named by the
/// administrator counts for its server and no other. Nothing follows a redirect, so a password goes where it was sent.
fn client_for(file: &ConfigState, origin: &str) -> Result<reqwest::Client, String> {
    let mut builder = reqwest::Client::builder()
        .redirect(reqwest::redirect::Policy::none())
        .connect_timeout(Duration::from_secs(20));
    if connection::uses_private_ca(file, origin) {
        builder = builder.use_rustls_tls().tls_built_in_root_certs(false);
        for certificate in &file.certificates {
            builder = builder.add_root_certificate(certificate.clone());
        }
    }
    builder.build().map_err(|error| error.to_string())
}

/// The server's own reason for refusing, when it gives one.
fn refusal(status: u16, body: &Value) -> String {
    body["error"]["message"]
        .as_str()
        .map(str::to_owned)
        .unwrap_or_else(|| format!("The server answered {status}."))
}

async fn read(response: reqwest::Response) -> Result<Value, String> {
    let status = response.status();
    let body: Value = response.json().await.unwrap_or(Value::Null);
    if status.is_success() {
        Ok(body)
    } else {
        Err(refusal(status.as_u16(), &body))
    }
}

fn unanswered(error: reqwest::Error) -> String {
    format!("The server did not answer: {error}")
}

fn text(body: &Value, field: &str) -> Result<String, String> {
    body[field]
        .as_str()
        .map(str::to_owned)
        .ok_or_else(|| "The server's answer is not a RepoMemo server's.".to_owned())
}

/// Signs in to a team server, by the rules a typed server address follows, and lists the organizations there.
#[tauri::command]
pub async fn move_sign_in(
    app: AppHandle,
    server: String,
    email: String,
    password: String,
    code: Option<String>,
) -> Result<SignedIn, String> {
    // The page names the address, so only the window that has a workspace to move may use this (V0.11.272).
    if !app.state::<Connection>().is_local() {
        return Err("Only a workspace on this computer can be moved.".to_owned());
    }
    let origin = connection::normalize_server_url(&server)?;
    let client = client_for(&app.state::<ConfigState>(), &origin)?;
    let response = client
        .post(format!("{origin}/v1/auth/login"))
        .json(&json!({ "email": email, "password": password, "mfa_code": code }))
        .timeout(Duration::from_secs(60))
        .send()
        .await
        .map_err(unanswered)?;
    let status = response.status();
    let body: Value = response.json().await.unwrap_or(Value::Null);
    if !status.is_success() {
        if body["error"]["code"] == "mfa_required" {
            return Ok(SignedIn {
                needs_code: true,
                origin,
                organizations: Vec::new(),
            });
        }
        return Err(refusal(status.as_u16(), &body));
    }
    let target = Target {
        access_token: text(&body, "access_token")?,
        refresh_token: text(&body, "refresh_token")?,
        origin: origin.clone(),
        client,
    };
    let listed = read(
        target
            .client
            .get(format!("{origin}/v1/organizations"))
            .bearer_auth(&target.access_token)
            .send()
            .await
            .map_err(unanswered)?,
    )
    .await?;
    keep(&app, target)?;
    Ok(SignedIn {
        needs_code: false,
        origin,
        organizations: organizations(&listed),
    })
}

fn organizations(listed: &Value) -> Vec<Organization> {
    listed
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|organization| {
            Some(Organization {
                id: organization["id"].as_str()?.to_owned(),
                name: organization["name"].as_str()?.to_owned(),
            })
        })
        .collect()
}

fn keep(app: &AppHandle, target: Target) -> Result<(), String> {
    *app.state::<Moving>()
        .0
        .lock()
        .map_err(|_| "state is locked".to_owned())? = Some(target);
    Ok(())
}

fn signed_in(app: &AppHandle) -> Result<Target, String> {
    app.state::<Moving>()
        .0
        .lock()
        .map_err(|_| "state is locked".to_owned())?
        .clone()
        .ok_or_else(|| "Sign in to the team server first.".to_owned())
}

/// Where the archive of the workspace being moved is kept until it has arrived.
fn archive_path(app: &AppHandle) -> Result<PathBuf, String> {
    Ok(local_server::home(app)?.join("moving").join("workspace.tar.gz"))
}

/// An id the server made: nothing that could change the address it is put into.
fn is_id(value: &str) -> bool {
    !value.is_empty()
        && value.len() <= 64
        && value
            .chars()
            .all(|character| character.is_ascii_alphanumeric() || matches!(character, '-' | '_'))
}

/// Writes the workspace's archive from the server on this computer to a file, a piece at a time.
async fn export(app: &AppHandle, workspace_id: &str, local_token: &str) -> Result<PathBuf, String> {
    let connection = app.state::<Connection>();
    let local = connection
        .current_origin_or_none()
        .filter(|_| connection.is_local())
        .ok_or("Only a workspace on this computer can be moved.")?;
    if !is_id(workspace_id) {
        return Err("That is not a workspace.".to_owned());
    }
    let mut response = reqwest::Client::builder()
        .no_proxy()
        .build()
        .map_err(|error| error.to_string())?
        .get(format!("{local}/v1/workspaces/{workspace_id}/export"))
        .bearer_auth(local_token)
        .send()
        .await
        .map_err(unanswered)?;
    if !response.status().is_success() {
        return read(response).await.map(|_| PathBuf::new());
    }
    let path = archive_path(app)?;
    let written = |error: std::io::Error| format!("The archive could not be written: {error}");
    if let Some(folder) = path.parent() {
        tokio::fs::create_dir_all(folder).await.map_err(written)?;
    }
    let mut file = tokio::fs::File::create(&path).await.map_err(written)?;
    while let Some(piece) = response.chunk().await.map_err(unanswered)? {
        file.write_all(&piece).await.map_err(written)?;
    }
    file.flush().await.map_err(written)?;
    Ok(path)
}

/// A new access token: sending a large archive can outlast one.
async fn refresh(target: &mut Target) -> Result<(), String> {
    let body = read(
        target
            .client
            .post(format!("{}/v1/auth/refresh", target.origin))
            .json(&json!({ "refresh_token": target.refresh_token }))
            .send()
            .await
            .map_err(unanswered)?,
    )
    .await?;
    target.access_token = text(&body, "access_token")?;
    target.refresh_token = text(&body, "refresh_token")?;
    Ok(())
}

/// Sends the archive from disk to the team server's import, or its dry run, and waits for the report. The server's own
/// limits apply, and its refusals are passed on in its words.
async fn send(app: &AppHandle, archive: &Path, organization_id: &str, dry_run: bool) -> Result<Value, String> {
    let mut target = signed_in(app)?;
    refresh(&mut target).await?;
    keep(app, target.clone())?;
    let file = tokio::fs::File::open(archive)
        .await
        .map_err(|_| "Check the workspace again: its archive is gone.".to_owned())?;
    let size = file.metadata().await.map_err(|error| error.to_string())?.len();
    let started = read(
        target
            .client
            .post(format!("{}/v1/workspaces/import", target.origin))
            .query(&[
                ("organization_id", organization_id),
                ("background", "true"),
                ("dry_run", if dry_run { "true" } else { "false" }),
            ])
            .bearer_auth(&target.access_token)
            .header("content-type", "application/gzip")
            // Announced, so a server without room refuses before anything is sent.
            .header("content-length", size)
            .body(reqwest::Body::from(file))
            .send()
            .await
            .map_err(unanswered)?,
    )
    .await?;
    let Some(job) = started["job_id"].as_str() else {
        // An older server answers with the report itself.
        return Ok(started);
    };
    let job = format!("{}/v1/workspaces/import/jobs/{job}", target.origin);
    loop {
        tokio::time::sleep(POLL).await;
        let response = target
            .client
            .get(&job)
            .bearer_auth(&target.access_token)
            .send()
            .await
            .map_err(unanswered)?;
        if response.status().as_u16() == 401 {
            refresh(&mut target).await?;
            keep(app, target.clone())?;
            continue;
        }
        let state = read(response).await?;
        match state["status"].as_str() {
            Some("done") => return Ok(state["report"].clone()),
            Some("failed") => {
                return Err(state["error"]
                    .as_str()
                    .unwrap_or("The server could not import the archive.")
                    .to_owned())
            }
            _ => {}
        }
    }
}

/// Exports the workspace and has the team server look at it without creating anything.
#[tauri::command]
pub async fn move_check(
    app: AppHandle,
    workspace_id: String,
    local_token: String,
    organization_id: String,
) -> Result<Value, String> {
    // Signed in before the work of exporting.
    signed_in(&app)?;
    let archive = export(&app, &workspace_id, &local_token).await?;
    send(&app, &archive, &organization_id, true).await
}

/// Imports the archive the check looked at.
#[tauri::command]
pub async fn move_import(app: AppHandle, organization_id: String) -> Result<Value, String> {
    let archive = archive_path(&app)?;
    let report = send(&app, &archive, &organization_id, false).await?;
    let _ = tokio::fs::remove_file(archive).await;
    Ok(report)
}

/// Signs out of the team server and removes the archive, whether the move happened or not.
#[tauri::command]
pub async fn move_end(app: AppHandle) -> Result<(), String> {
    let target = app
        .state::<Moving>()
        .0
        .lock()
        .map_err(|_| "state is locked".to_owned())?
        .take();
    if let Some(target) = target {
        let _ = target
            .client
            .post(format!("{}/v1/auth/logout", target.origin))
            .json(&json!({ "refresh_token": target.refresh_token }))
            .timeout(Duration::from_secs(10))
            .send()
            .await;
    }
    let _ = tokio::fs::remove_file(archive_path(&app)?).await;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_servers_reason_is_passed_on() {
        let body = json!({ "error": { "code": "archive_too_large", "message": "This archive is too large." } });
        assert_eq!(refusal(413, &body), "This archive is too large.");
        assert_eq!(refusal(502, &Value::Null), "The server answered 502.");
    }

    #[test]
    fn only_an_id_goes_into_an_address() {
        assert!(is_id("ws_01J8-abc"));
        assert!(!is_id("../system"));
        assert!(!is_id("a?b=1"));
        assert!(!is_id(""));
    }

    #[test]
    fn organizations_are_read_from_the_servers_list() {
        let listed = json!([{ "id": "o1", "name": "Acme" }, { "name": "no id" }]);
        let found = organizations(&listed);
        assert_eq!(found.len(), 1);
        assert_eq!(found[0].name, "Acme");
    }
}
