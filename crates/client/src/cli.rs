use crate::commands::Command;

use clap::Parser;

/// Talks to your wip-wip server, starting it first if it isn't running.
#[derive(Debug, Parser)]
#[command(version, about)]
pub(crate) struct Cli {
    #[command(subcommand)]
    pub(crate) command: Command,
}
