//! `wip-wip-server`: an axum server that answers `GET /health` on a Unix
//! socket. `wip-wip` uploads it to a WSL distro and starts it detached.

#[cfg(unix)]
mod server;

#[cfg(all(test, unix))]
mod tests;

#[cfg(unix)]
use crate::server::{Args, run};

#[cfg(unix)]
use clap::Parser;
use std::process::ExitCode;
#[cfg(unix)]
use tracing_subscriber::{EnvFilter, filter::LevelFilter};

#[cfg(unix)]
fn main() -> ExitCode {
    let args = Args::parse();

    // stderr is redirected to server.log by the client that starts us.
    tracing_subscriber::fmt()
        .with_env_filter(
            EnvFilter::builder()
                .with_default_directive(LevelFilter::INFO.into())
                .from_env_lossy(),
        )
        .with_writer(std::io::stderr)
        .with_ansi(false)
        .init();

    match run(&args) {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("{e}");
            ExitCode::FAILURE
        }
    }
}

#[cfg(not(unix))]
fn main() -> ExitCode {
    eprintln!("wip-wip-server runs only on unix");
    ExitCode::FAILURE
}
