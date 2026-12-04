//! wip-wip client: sends one request to the user's wip-wip server, starting
//! the server first when none is running.
//!
//! ```text
//! client health
//! client git git@github.com:TonyMarkham/wip-wip.git
//! client fetch ~/git/wip-wip --remote origin
//! ```

mod cli;
mod commands;
mod error;
mod server_connection;
mod sign_in;

#[cfg(test)]
mod tests;

pub(crate) use crate::error::{Error as ClientError, result::Result as ClientResult};

use crate::cli::Cli;

use clap::Parser as _;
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

fn run() -> ClientResult<()> {
    let cli = Cli::parse();
    // One request at a time, so one thread is enough.
    tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .map_err(|e| ClientError::runtime(format!("failed to start the tokio runtime: {e}")))?
        .block_on(cli.command.execute())
}
