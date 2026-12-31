//! Running the server until it is asked to stop: what `main` and the Windows service both do (V0.4.33).

use std::{future::Future, io::Read};

use tokio::{net::TcpListener, sync::oneshot};
use tracing::info;

use crate::{init_logging, serve, stderr_line, ServerConfig};

/// Starts the server and serves until `shutdown` resolves, then stops it cleanly (V0.4.6). Returns the exit code:
/// 0 after a clean stop, 1 when the configuration, the data folders or the start were refused.
pub async fn run_server(shutdown: impl Future<Output = ()>) -> i32 {
    // Console, in-memory buffer for System › Logs and optional daily files;
    // levels and format follow the environment until a system administrator
    // changes them in System › Settings.
    if let Err(error) = init_logging() {
        eprintln!("Invalid RepoMemo logging configuration: {error:#}");
        return 1;
    }

    let config = match ServerConfig::from_env() {
        Ok(config) => config,
        Err(error) => {
            eprintln!(
                "{}",
                stderr_line("error", &format!("Invalid RepoMemo server configuration: {error:#}"))
            );
            return 1;
        }
    };
    // A read-only, full or networked data folder is named now, not by a failure later on.
    let folders = crate::startup_report(&config);
    for warning in &folders.warnings {
        tracing::warn!("{warning}");
    }
    if let Some(error) = folders.errors.first() {
        tracing::error!("{error}");
        eprintln!(
            "{}",
            stderr_line("error", &format!("RepoMemo cannot use its data folders: {error}"))
        );
        return 1;
    }
    if let Some(url) = &config.traces_url {
        crate::traces::start(url);
    }
    let address = config.bind_address;
    let limits = crate::ConnectionLimits {
        header_read_timeout: config.header_read_timeout,
        idle_timeout: config.idle_timeout,
        http2_keep_alive: config.http2_keep_alive,
        max_connections: config.max_connections,
    };
    let shutdown_grace = config.shutdown_grace;
    let listener = match TcpListener::bind(address).await {
        Ok(listener) => listener,
        Err(error) => {
            eprintln!(
                "{}",
                stderr_line("error", &format!("RepoMemo cannot listen on {address}: {error}"))
            );
            return 1;
        }
    };

    info!(%address, "RepoMemo shared-backend foundation is listening");
    let server = match crate::start(config).await {
        Ok(server) => server,
        Err(error) => {
            eprintln!(
                "{}",
                stderr_line("error", &format!("RepoMemo could not start: {error:#}"))
            );
            return 1;
        }
    };
    let app = server.router();
    // On a stop: the live streams end, running requests finish within the grace, then the work stops,
    // interrupted jobs are closed and the write-ahead log is folded back (V0.4.6).
    let served = serve(listener, app, limits, shutdown_grace, async {
        shutdown.await;
        server.begin_closing().await;
    })
    .await;
    server.finish().await;
    match served {
        Ok(()) => {
            info!("RepoMemo server stopped");
            0
        }
        Err(error) => {
            eprintln!(
                "{}",
                stderr_line("error", &format!("RepoMemo server stopped unexpectedly: {error}"))
            );
            1
        }
    }
}

/// Set by the desktop app, which holds the other end of its server's input for as long as it lives.
const EXIT_WITH_APP: &str = "REPOMEMO_EXIT_WITH_APP";

/// Resolves when `input` ends: whoever held the other end is gone, however it went.
fn input_ended(mut input: impl Read + Send + 'static) -> oneshot::Receiver<()> {
    let (ended, waiting) = oneshot::channel();
    // A thread of its own: a blocking task would keep the runtime from stopping on any other signal.
    std::thread::spawn(move || {
        if let Err(error) = std::io::copy(&mut input, &mut std::io::sink()) {
            tracing::warn!(%error, "The input of the app that started this server could not be read");
        }
        if ended.send(()).is_err() {
            tracing::debug!("The server was already stopping when its app ended");
        }
    });
    waiting
}

/// Resolves when the app that started this server has ended; never for a server started any other way.
async fn app_gone() {
    if std::env::var(EXIT_WITH_APP).as_deref() != Ok("1") {
        return std::future::pending().await;
    }
    // An error means the thread is gone without a word: the server stops, as when its app ends.
    if input_ended(std::io::stdin()).await.is_err() {
        tracing::warn!("The app that started this server can no longer be watched");
    }
}

/// Resolves when the desktop app that started the server ends, on Ctrl-C, or SIGTERM on Unix (what service managers and
/// containers send), so in-flight requests finish before the process exits.
pub async fn shutdown_signal() {
    let ctrl_c = async {
        if let Err(error) = tokio::signal::ctrl_c().await {
            tracing::error!(error = %error, "Failed to listen for Ctrl-C");
            std::future::pending::<()>().await;
        }
    };
    #[cfg(unix)]
    let terminate = async {
        match tokio::signal::unix::signal(tokio::signal::unix::SignalKind::terminate()) {
            Ok(mut signal) => {
                signal.recv().await;
            }
            Err(error) => {
                tracing::error!(error = %error, "Failed to listen for SIGTERM");
                std::future::pending::<()>().await;
            }
        }
    };
    #[cfg(not(unix))]
    let terminate = std::future::pending::<()>();
    tokio::select! {
        _ = ctrl_c => {}
        _ = terminate => {}
        _ = app_gone() => {}
    }
    info!("Shutdown requested; finishing in-flight requests");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn the_end_of_the_apps_input_is_noticed() {
        assert!(input_ended(std::io::Cursor::new(b"ignored".to_vec())).await.is_ok());
    }
}
