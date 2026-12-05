// The server and proxy need Unix sockets, so on other platforms only the error path is built and
// the error constructors and arguments it does not use are left unused.
#![cfg_attr(not(unix), allow(dead_code))]

mod args;
#[cfg(unix)]
mod daemon;
mod error;

// ---------------------------------------------------------------------------------------------- //

pub use crate::error::{Error as WipServerError, result::Result as WipServerResult};

// ---------------------------------------------------------------------------------------------- //

use crate::args::{CliArgs, Command};

use std::{
    io::{self, IsTerminal},
    process::ExitCode,
};

use clap::Parser;
use tracing_subscriber::{EnvFilter, filter::LevelFilter};

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("{e}");
            ExitCode::FAILURE
        }
    }
}

fn run() -> WipServerResult<()> {
    let args = CliArgs::parse();
    init_tracing()?;
    dispatch(args.command)
}

/// Sends logs to stderr, filtered by `RUST_LOG` (default `info`). Stdout is never used for logs,
/// because in `proxy` mode it carries the protocol.
fn init_tracing() -> WipServerResult<()> {
    let filter = EnvFilter::builder()
        .with_default_directive(LevelFilter::INFO.into())
        .from_env()
        .map_err(|e| WipServerError::logging(format!("failed to parse RUST_LOG: {e}")))?;
    tracing_subscriber::fmt()
        .with_env_filter(filter)
        .with_writer(io::stderr)
        .with_ansi(io::stderr().is_terminal())
        .try_init()
        .map_err(|e| {
            WipServerError::logging(format!("failed to install the tracing subscriber: {e}"))
        })
}

#[cfg(unix)]
fn dispatch(command: Command) -> WipServerResult<()> {
    use crate::daemon::{Launcher, Server, ServerPaths};

    use wip_proxy::Relay;

    let paths = ServerPaths::from_current_exe()?;
    match command {
        Command::Serve => Server::bind(&paths)?.run(),
        Command::Proxy => {
            let socket = Launcher::new(paths).connect_or_start()?;
            Relay::new(socket).run().map_err(|e| {
                WipServerError::proxy(format!(
                    "failed to relay between stdio and the server socket: {e}"
                ))
            })
        }
    }
}

#[cfg(not(unix))]
fn dispatch(_command: Command) -> WipServerResult<()> {
    Err(WipServerError::unsupported_platform(
        "failed to run wip-server: it runs only on Linux, inside a WSL distro".to_owned(),
    ))
}
