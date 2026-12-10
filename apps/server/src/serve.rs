//! The accept loop: what `axum::serve` does, plus a limit on how long a client
//! may take to send its request headers (review N7). Without one, a client
//! that opens connections and trickles bytes holds them for as long as it
//! likes (slowloris). Since V0.11.244 it also pings HTTP/2 connections, closes
//! one on which nothing moves, and holds a bounded number at once.

use std::{
    future::Future,
    io,
    net::SocketAddr,
    pin::Pin,
    sync::Arc,
    task::{Context, Poll},
    time::Duration,
};

use axum::{extract::ConnectInfo, Extension, Router};
use hyper_util::{
    rt::{TokioExecutor, TokioIo, TokioTimer},
    server::{conn::auto::Builder, graceful::GracefulShutdown},
    service::TowerToHyperService,
};
use tokio::{
    io::{AsyncRead, AsyncWrite, ReadBuf},
    net::{TcpListener, TcpStream},
    sync::Semaphore,
};

/// How long an HTTP/2 client has to answer a ping before its connection is closed.
const HTTP2_PING_TIMEOUT: Duration = Duration::from_secs(20);

/// What one connection, and all of them together, may take. A zero turns that limit off.
#[derive(Debug, Clone, Copy)]
pub struct ConnectionLimits {
    /// The time a client has to send its request headers.
    pub header_read_timeout: Duration,
    /// The time a connection may stay with nothing moving either way.
    pub idle_timeout: Duration,
    /// How often an HTTP/2 connection is asked whether it is still there.
    pub http2_keep_alive: Duration,
    /// Connections held at once; the next one waits to be accepted.
    pub max_connections: usize,
}

/// A connection that fails once nothing has moved on it, either way, for `limit`.
struct Idle {
    stream: TcpStream,
    limit: Duration,
    timer: Option<Pin<Box<tokio::time::Sleep>>>,
}

impl Idle {
    fn new(stream: TcpStream, limit: Duration) -> Self {
        let timer = (!limit.is_zero()).then(|| Box::pin(tokio::time::sleep(limit)));
        Self { stream, limit, timer }
    }

    /// Passes on what the stream said, starting the time again when something moved and ending the connection when
    /// nothing has for too long.
    fn watch<T>(&mut self, cx: &mut Context<'_>, result: Poll<io::Result<T>>) -> Poll<io::Result<T>> {
        let Some(timer) = self.timer.as_mut() else {
            return result;
        };
        match result {
            Poll::Ready(result) => {
                timer.as_mut().reset(tokio::time::Instant::now() + self.limit);
                Poll::Ready(result)
            }
            Poll::Pending => match timer.as_mut().poll(cx) {
                Poll::Ready(()) => Poll::Ready(Err(io::Error::new(
                    io::ErrorKind::TimedOut,
                    "nothing moved on the connection for too long",
                ))),
                Poll::Pending => Poll::Pending,
            },
        }
    }
}

impl AsyncRead for Idle {
    fn poll_read(mut self: Pin<&mut Self>, cx: &mut Context<'_>, buffer: &mut ReadBuf<'_>) -> Poll<io::Result<()>> {
        let result = Pin::new(&mut self.stream).poll_read(cx, buffer);
        self.watch(cx, result)
    }
}

impl AsyncWrite for Idle {
    fn poll_write(mut self: Pin<&mut Self>, cx: &mut Context<'_>, data: &[u8]) -> Poll<io::Result<usize>> {
        let result = Pin::new(&mut self.stream).poll_write(cx, data);
        self.watch(cx, result)
    }

    fn poll_write_vectored(
        mut self: Pin<&mut Self>,
        cx: &mut Context<'_>,
        data: &[io::IoSlice<'_>],
    ) -> Poll<io::Result<usize>> {
        let result = Pin::new(&mut self.stream).poll_write_vectored(cx, data);
        self.watch(cx, result)
    }

    fn is_write_vectored(&self) -> bool {
        self.stream.is_write_vectored()
    }

    fn poll_flush(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<io::Result<()>> {
        Pin::new(&mut self.stream).poll_flush(cx)
    }

    fn poll_shutdown(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<io::Result<()>> {
        Pin::new(&mut self.stream).poll_shutdown(cx)
    }
}

/// Serves `app` on `listener` until `shutdown` resolves; then it stops listening, so no new connection is
/// taken, and running requests get `grace` to finish (V0.4.6).
pub async fn serve(
    listener: TcpListener,
    app: Router,
    limits: ConnectionLimits,
    grace: Duration,
    shutdown: impl Future<Output = ()>,
) -> std::io::Result<()> {
    let mut builder = Builder::new(TokioExecutor::new());
    if !limits.header_read_timeout.is_zero() {
        builder
            .http1()
            .timer(TokioTimer::new())
            .header_read_timeout(limits.header_read_timeout);
    }
    if !limits.http2_keep_alive.is_zero() {
        builder
            .http2()
            .timer(TokioTimer::new())
            .keep_alive_interval(limits.http2_keep_alive)
            .keep_alive_timeout(HTTP2_PING_TIMEOUT);
    }
    let places = (limits.max_connections > 0).then(|| Arc::new(Semaphore::new(limits.max_connections)));
    let graceful = GracefulShutdown::new();
    tokio::pin!(shutdown);
    loop {
        // A place is taken before the connection is, so one too many waits in the system's queue.
        let place = match &places {
            Some(places) => tokio::select! {
                place = places.clone().acquire_owned() => place.ok(),
                _ = &mut shutdown => break,
            },
            None => None,
        };
        let (stream, peer): (_, SocketAddr) = tokio::select! {
            accepted = listener.accept() => match accepted {
                Ok(connection) => connection,
                Err(error) => {
                    // Usually too many open files: back off instead of spinning.
                    tracing::warn!(error = %error, "Could not accept a connection");
                    tokio::time::sleep(Duration::from_millis(100)).await;
                    continue;
                }
            },
            _ = &mut shutdown => break,
        };
        // The peer address keys the sign-in rate limits.
        let service = TowerToHyperService::new(app.clone().layer(Extension(ConnectInfo(peer))));
        let connection = builder
            .serve_connection_with_upgrades(TokioIo::new(Idle::new(stream, limits.idle_timeout)), service)
            .into_owned();
        let watched = graceful.watch(connection);
        tokio::spawn(async move {
            // Given back when the connection ends.
            let _place = place;
            if let Err(error) = watched.await {
                tracing::debug!(error = %error, "Connection ended with an error");
            }
        });
    }
    // The address stops answering now: a request that arrives from here on is refused by the system.
    drop(listener);
    tokio::select! {
        _ = graceful.shutdown() => {}
        _ = tokio::time::sleep(grace) => {
            tracing::warn!(grace_seconds = grace.as_secs(), "Some connections were still open after the shutdown grace period");
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use tokio::io::{AsyncReadExt, AsyncWriteExt};

    fn limits(header_read_timeout: Duration, idle_timeout: Duration, max_connections: usize) -> ConnectionLimits {
        ConnectionLimits {
            header_read_timeout,
            idle_timeout,
            http2_keep_alive: Duration::from_secs(30),
            max_connections,
        }
    }

    /// One request on an open connection; the answer up to the end of its body.
    async fn ping(stream: &mut tokio::net::TcpStream) -> String {
        stream
            .write_all(b"GET /ping HTTP/1.1\r\nHost: test\r\n\r\n")
            .await
            .unwrap();
        let mut answer = Vec::new();
        let mut buffer = [0u8; 512];
        while !answer.ends_with(b"pong") {
            let read = stream.read(&mut buffer).await.unwrap();
            assert!(read > 0, "the connection closed before the answer");
            answer.extend_from_slice(&buffer[..read]);
        }
        String::from_utf8_lossy(&answer).into_owned()
    }

    #[tokio::test]
    async fn a_connection_on_which_nothing_moves_is_closed() {
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let address = listener.local_addr().unwrap();
        let app = Router::new().route("/ping", axum::routing::get(|| async { "pong" }));
        let server = tokio::spawn(serve(
            listener,
            app,
            limits(Duration::ZERO, Duration::from_millis(300), 0),
            Duration::from_secs(1),
            std::future::pending::<()>(),
        ));
        let mut client = tokio::net::TcpStream::connect(address).await.unwrap();
        assert!(ping(&mut client).await.starts_with("HTTP/1.1 200"));
        let mut rest = Vec::new();
        let closed = tokio::time::timeout(Duration::from_secs(5), client.read_to_end(&mut rest)).await;
        assert!(closed.is_ok(), "the idle connection was kept");
        server.abort();
    }

    #[tokio::test]
    async fn a_connection_over_the_limit_waits_until_one_closes() {
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let address = listener.local_addr().unwrap();
        let app = Router::new().route("/ping", axum::routing::get(|| async { "pong" }));
        let server = tokio::spawn(serve(
            listener,
            app,
            limits(Duration::ZERO, Duration::ZERO, 1),
            Duration::from_secs(1),
            std::future::pending::<()>(),
        ));
        let mut first = tokio::net::TcpStream::connect(address).await.unwrap();
        ping(&mut first).await;
        let mut second = tokio::net::TcpStream::connect(address).await.unwrap();
        let early = tokio::time::timeout(Duration::from_millis(500), ping(&mut second)).await;
        assert!(
            early.is_err(),
            "the second was answered while the first held the only place"
        );
        drop(first);
        let mut buffer = [0u8; 512];
        let late = tokio::time::timeout(Duration::from_secs(5), second.read(&mut buffer)).await;
        assert!(late.is_ok_and(|read| read.is_ok_and(|read| read > 0)), "its turn came");
        server.abort();
    }

    #[tokio::test]
    async fn a_client_that_never_finishes_its_headers_is_disconnected() {
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let address = listener.local_addr().unwrap();
        let app = Router::new().route("/ping", axum::routing::get(|| async { "pong" }));
        let (stop, stopped) = tokio::sync::oneshot::channel::<()>();
        let server = tokio::spawn(serve(
            listener,
            app,
            limits(Duration::from_millis(300), Duration::ZERO, 0),
            Duration::from_secs(5),
            async {
                let _ = stopped.await;
            },
        ));

        // A normal request still works.
        let mut good = tokio::net::TcpStream::connect(address).await.unwrap();
        good.write_all(b"GET /ping HTTP/1.1\r\nHost: test\r\nConnection: close\r\n\r\n")
            .await
            .unwrap();
        let mut answer = String::new();
        good.read_to_string(&mut answer).await.unwrap();
        assert!(answer.starts_with("HTTP/1.1 200"), "{answer}");
        assert!(answer.ends_with("pong"));

        // Headers that stop halfway are cut off by the server.
        let mut slow = tokio::net::TcpStream::connect(address).await.unwrap();
        slow.write_all(b"GET /ping HTTP/1.1\r\nHost: te").await.unwrap();
        let mut rest = Vec::new();
        let read = tokio::time::timeout(Duration::from_secs(5), slow.read_to_end(&mut rest)).await;
        assert!(read.is_ok(), "the server kept the half-sent request open");

        let _ = stop.send(());
        let _ = tokio::time::timeout(Duration::from_secs(5), server).await;
    }
}
