use crate::server::{
    Args, VERSION,
    error::{Error, Result},
    get_health,
    pid_file::PidFile,
};

use wip_wip_socket::UnixSocketListener;

use axum::{Router, routing::get};
use std::{io::ErrorKind, path::Path};
use tokio::signal::unix::{SignalKind, signal};

const HEALTH_ROUTE: &str = "/health";

/// Writes the pid file, serves until SIGTERM or SIGINT, then removes the
/// socket and the pid file.
///
/// File work happens here, outside the runtime, so no async task blocks.
pub(crate) fn run(args: &Args) -> Result<()> {
    let pid_file = PidFile::create(&args.pid_file)?;
    // A socket left by a server that was killed would make bind fail.
    remove_socket_file(&args.socket)?;

    // One request at a time from one client: a single thread is enough.
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .map_err(|e| Error::runtime(format!("building the tokio runtime failed: {e}")))?;
    let served = runtime.block_on(serve(&args.socket));
    drop(runtime);

    let removed = remove_socket_file(&args.socket);
    drop(pid_file);
    served.and(removed)
}

async fn serve(socket: &Path) -> Result<()> {
    let listener = UnixSocketListener::bind(socket).map_err(|e| Error::socket(e.to_string()))?;
    let mut terminate = signal(SignalKind::terminate())
        .map_err(|e| Error::signal(format!("installing the SIGTERM handler failed: {e}")))?;
    let mut interrupt = signal(SignalKind::interrupt())
        .map_err(|e| Error::signal(format!("installing the SIGINT handler failed: {e}")))?;

    let app = Router::new().route(HEALTH_ROUTE, get(get_health));
    tracing::info!(socket = %socket.display(), version = VERSION, pid = std::process::id(), "listening");

    axum::serve(listener, app)
        .with_graceful_shutdown(async move {
            tokio::select! {
                _ = terminate.recv() => {}
                _ = interrupt.recv() => {}
            }
            tracing::info!("shutting down");
        })
        .await
        .map_err(|e| Error::serve(format!("serving on {} failed: {e}", socket.display())))
}

fn remove_socket_file(path: &Path) -> Result<()> {
    match std::fs::remove_file(path) {
        Ok(()) => Ok(()),
        Err(e) if e.kind() == ErrorKind::NotFound => Ok(()),
        Err(e) => Err(Error::socket(format!(
            "removing socket {} failed: {e}",
            path.display()
        ))),
    }
}
