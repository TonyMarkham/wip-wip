use crate::args::Command;

// ---------------------------------------------------------------------------------------------- //

use clap::Parser;

/// The server that `wip-client` installs into a WSL distro and reaches through `wsl.exe`.
#[derive(Debug, Parser)]
#[command(version, about)]
pub(crate) struct CliArgs {
    /// What to run.
    #[command(subcommand)]
    pub(crate) command: Command,
}
