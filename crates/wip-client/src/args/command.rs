use wip_transport::DistroName;

use clap::Subcommand;

/// The subcommands of `wip-client`.
#[derive(Debug, Clone, PartialEq, Eq, Subcommand)]
pub(crate) enum Command {
    /// Without DISTRO, prints the command line that connects to each installed WSL distro. With
    /// DISTRO, installs the server into it if needed, starts it, calls /health and prints the
    /// result.
    Connect {
        /// The installed WSL distro to connect to, as `wsl.exe --list` names it.
        distro: Option<DistroName>,
    },
}
