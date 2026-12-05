use crate::args::Command;

// ---------------------------------------------------------------------------------------------- //

use clap::Parser;

/// Installs `wip-server` into a WSL distro and talks to it through `wsl.exe`.
#[derive(Debug, Parser)]
#[command(version, about)]
pub(crate) struct CliArgs {
    /// What to run.
    #[command(subcommand)]
    pub(crate) command: Command,
}
