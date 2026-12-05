mod args;
mod connect;
mod error;

// ---------------------------------------------------------------------------------------------- //

pub use crate::error::{Error as WipClientError, result::Result as WipClientResult};

// ---------------------------------------------------------------------------------------------- //

use crate::{
    args::{CliArgs, Command},
    connect::ConnectCommand,
};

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

fn run() -> WipClientResult<()> {
    let args = CliArgs::parse();
    init_tracing()?;
    match args.command {
        Command::Connect { distro } => ConnectCommand::new(distro).run(),
    }
}

/// Sends logs to stderr, filtered by `RUST_LOG` (default `info`), so stdout holds only the
/// command's output.
fn init_tracing() -> WipClientResult<()> {
    let filter = EnvFilter::builder()
        .with_default_directive(LevelFilter::INFO.into())
        .from_env()
        .map_err(|e| WipClientError::logging(format!("failed to parse RUST_LOG: {e}")))?;
    tracing_subscriber::fmt()
        .with_env_filter(filter)
        .with_writer(io::stderr)
        .with_ansi(io::stderr().is_terminal())
        .try_init()
        .map_err(|e| {
            WipClientError::logging(format!("failed to install the tracing subscriber: {e}"))
        })
}
