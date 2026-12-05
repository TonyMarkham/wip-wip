use crate::server::VERSION;

use clap::Parser;
use std::path::PathBuf;

/// Command-line arguments. The client passes absolute paths for both files.
#[derive(Debug, Parser)]
#[command(version = VERSION, about = "Health server installed by wip-wip")]
pub(crate) struct Args {
    /// Unix socket to listen on.
    #[arg(long)]
    pub(crate) socket: PathBuf,

    /// File to write this process's pid to.
    #[arg(long)]
    pub(crate) pid_file: PathBuf,
}
