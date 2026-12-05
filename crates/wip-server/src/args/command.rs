use clap::Subcommand;

/// The subcommands of `wip-server`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Subcommand)]
pub(crate) enum Command {
    /// Runs the server: listens on its Unix socket, next to this binary, and answers requests.
    Serve,
    /// Relays stdin and stdout to the server's Unix socket, starting the server first if it is
    /// not running. The client runs this through `wsl.exe`.
    Proxy,
}
