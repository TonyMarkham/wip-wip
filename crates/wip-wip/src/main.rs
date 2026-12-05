//! `wip-wip`: installs wip-wip-server in a WSL distro over SSH, connects to
//! it through an SSH tunnel to its Unix socket, and prints its health.

mod cli;
mod command;
mod config;
mod distro_name;
mod error;
mod health;
mod health_status;
mod remote_paths;
mod server_config;
mod server_manager;
mod ssh;
mod wsl_config;

#[cfg(test)]
mod tests;

use crate::{
    cli::Cli,
    config::{CONFIG_FILE, Config},
    error::{Error, Result},
};

use clap::Parser;
use std::{path::Path, process::ExitCode};
use tracing_subscriber::{EnvFilter, filter::LevelFilter};

fn main() -> ExitCode {
    tracing_subscriber::fmt()
        .with_env_filter(
            EnvFilter::builder()
                .with_default_directive(LevelFilter::WARN.into())
                .from_env_lossy(),
        )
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

fn run() -> Result<()> {
    let cli = Cli::parse();
    let config = Config::load(Path::new(CONFIG_FILE))?;

    // One SSH session and one request at a time: a single thread is enough.
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .map_err(|e| Error::runtime(format!("building the tokio runtime failed: {e}")))?;
    runtime.block_on(cli.command.run(&config))
}
