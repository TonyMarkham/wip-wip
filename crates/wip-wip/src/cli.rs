use crate::{command::Command, server_manager::EXPECTED_VERSION};

use clap::Parser;

/// Command-line arguments.
#[derive(Debug, Parser)]
#[command(version = EXPECTED_VERSION, about = "Installs wip-wip-server in a WSL distro and prints its health")]
pub(crate) struct Cli {
    #[command(subcommand)]
    pub(crate) command: Command,
}
