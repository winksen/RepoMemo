//! A local speech program (V0.14.155): given a recording's path, it prints VTT or SRT. Nothing is sent anywhere.

use std::path::{Path, PathBuf};
use std::process::Stdio;
use std::time::Duration;

use anyhow::{Context, Result};
use repomemo_domain::ArtifactSummary;

/// How long one recording may take.
const LIMIT: Duration = Duration::from_secs(30 * 60);

pub(crate) async fn transcribe(program: &Path, summary: &ArtifactSummary, bytes: &[u8]) -> Result<String> {
    let extension = summary.path.rsplit('.').next().unwrap_or("bin").to_ascii_lowercase();
    let file: PathBuf = std::env::temp_dir().join(format!("repomemo-recording-{}.{extension}", summary.id));
    tokio::fs::write(&file, bytes).await.context("The recording could not be set aside for reading")?;
    let mut command = tokio::process::Command::new(program);
    command.arg(&file).env_clear().stdin(Stdio::null()).stderr(Stdio::null()).kill_on_drop(true);
    for name in ["PATH", "SystemRoot", "HOME", "TEMP", "TMP", "LD_LIBRARY_PATH"] {
        if let Some(value) = std::env::var_os(name) {
            command.env(name, value);
        }
    }
    let answer = tokio::time::timeout(LIMIT, command.output()).await;
    let _ = tokio::fs::remove_file(&file).await;
    let answer = answer
        .context("The speech program took too long")?
        .context("The speech program could not be started")?;
    anyhow::ensure!(answer.status.success(), "The speech program failed");
    Ok(String::from_utf8_lossy(&answer.stdout).into_owned())
}
