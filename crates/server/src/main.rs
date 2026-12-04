//! wip-wip-server: one per user, started by the client when none is
//! running. Serves HTTP through axum over the user's local socket (a named
//! pipe on Windows, a Unix domain socket on Linux and macOS).

mod agent;
mod cancel_on_drop;
mod error;
mod get_branches;
mod health;
mod remote_branches;
mod router;
mod server_lock;
mod sign_in;

#[cfg(test)]
mod tests;

pub(crate) use crate::error::{Error as ServerError, result::Result as ServerResult};

use crate::{router::router, server_lock::ServerLock};

use axum_interprocess::LocalSocketListener;

use std::process::ExitCode;
use tracing_subscriber::EnvFilter;

fn main() -> ExitCode {
    tracing_subscriber::fmt()
        .with_env_filter(EnvFilter::from_default_env())
        .with_writer(std::io::stderr)
        .init();
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("{e}");
            ExitCode::FAILURE
        }
    }
}

fn run() -> ServerResult<()> {
    // Held for the server's whole life.
    let Some(_lock) = ServerLock::acquire()? else {
        tracing::info!("another server already owns this user's socket");
        return Ok(());
    };
    tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .build()
        .map_err(|e| ServerError::runtime(format!("failed to start the tokio runtime: {e}")))?
        .block_on(serve())
}

async fn serve() -> ServerResult<()> {
    let listener = common::bind_listener()
        .map_err(|e| ServerError::bind(format!("failed to bind the local socket: {e}")))?;
    axum::serve(LocalSocketListener::from(listener), router())
        .await
        .map_err(|e| ServerError::serve(format!("serving http over the local socket failed: {e}")))
}
