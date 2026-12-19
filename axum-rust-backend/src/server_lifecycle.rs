use std::{
    future::{Future, IntoFuture},
    io,
    net::SocketAddr,
    time::Duration,
};

use axum::Router;
use tokio::{net::TcpListener, signal, sync::oneshot, time::timeout};

pub async fn run_server(
    app: Router,
    addr: SocketAddr,
    shutdown_timeout: Duration,
) -> io::Result<()> {
    let listener = TcpListener::bind(addr).await?;
    serve_until(listener, app, shutdown_timeout, wait_for_signal()).await
}

async fn serve_until(
    listener: TcpListener,
    app: Router,
    shutdown_timeout: Duration,
    signal: impl Future<Output = ()>,
) -> io::Result<()> {
    let (stop, stopped) = oneshot::channel();
    let server = axum::serve(listener, app)
        .with_graceful_shutdown(async {
            let _ = stopped.await;
        })
        .into_future();
    tokio::pin!(server);

    tokio::select! {
        result = &mut server => return result,
        () = signal => {
            let _ = stop.send(());
        }
    }

    // Limit the drain phase only. Normal operation has no deadline.
    timeout(shutdown_timeout, server).await?
}

/// Wait for a signal or a caller-specified deadline. The server itself waits
/// indefinitely for a signal before starting its drain timeout.
pub async fn shutdown_signal(shutdown_timeout: Duration) {
    let _ = timeout(shutdown_timeout, wait_for_signal()).await;
}

async fn wait_for_signal() {
    let ctrl_c = async {
        let _ = signal::ctrl_c().await;
    };

    #[cfg(unix)]
    let terminate = async {
        if let Ok(mut sigterm) = signal::unix::signal(signal::unix::SignalKind::terminate()) {
            let _ = sigterm.recv().await;
        }
    };

    #[cfg(not(unix))]
    let terminate = std::future::pending::<()>();

    tokio::select! {
        _ = ctrl_c => {}
        _ = terminate => {}
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::routing::get;
    use std::sync::Arc;
    use tokio::sync::Notify;

    #[tokio::test]
    async fn shutdown_signal_times_out() {
        let start = tokio::time::Instant::now();
        shutdown_signal(Duration::from_millis(25)).await;
        assert!(start.elapsed() >= Duration::from_millis(25));
    }

    #[tokio::test]
    async fn idle_server_outlives_drain_deadline() -> io::Result<()> {
        let server = run_server(
            Router::new(),
            ([127, 0, 0, 1], 0).into(),
            Duration::from_millis(20),
        );
        assert!(timeout(Duration::from_millis(200), server).await.is_err());
        Ok(())
    }

    #[tokio::test]
    async fn idle_server_stops_on_signal() -> io::Result<()> {
        let listener = TcpListener::bind("127.0.0.1:0").await?;
        let limit = Duration::from_secs(2);
        timeout(limit, serve_until(listener, Router::new(), limit, async {})).await?
    }

    #[tokio::test]
    async fn blocked_request_cannot_stall_shutdown() -> io::Result<()> {
        let listener = TcpListener::bind("127.0.0.1:0").await?;
        let addr = listener.local_addr()?;
        let started = Arc::new(Notify::new());
        let signal = started.clone();
        let app = Router::new().route(
            "/",
            get(move || async move {
                started.notify_one();
                std::future::pending::<()>().await
            }),
        );
        let server = serve_until(listener, app, Duration::from_millis(50), signal.notified());
        let client = reqwest::Client::builder()
            .no_proxy()
            .build()
            .map_err(io::Error::other)?;
        let request = client.get(format!("http://{addr}/")).send();
        let result = timeout(Duration::from_secs(5), async {
            tokio::select! {
                result = server => result,
                _ = request => panic!("blocked handler returned before the drain deadline"),
            }
        })
        .await?;
        assert!(matches!(result, Err(e) if e.kind() == io::ErrorKind::TimedOut));
        Ok(())
    }
}
