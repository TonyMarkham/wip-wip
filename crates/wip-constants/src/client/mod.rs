/// The name this binary is run as, used in the command lines it prints.
pub const CLIENT_BIN_NAME: &str = "wip-client";

/// The subcommand whose command lines are printed. It must match
/// [`Command::Connect`](crate::args::Command::Connect).
pub const CLIENT_CONNECT_SUBCOMMAND: &str = "connect";

/// The only architecture the server is built for (`x86_64-unknown-linux-musl`), as `uname -m`
/// prints it.
pub const SUPPORTED_ARCH: &str = "x86_64";

/// Prints the machine hardware name.
pub const UNAME: &str = "uname";

/// Makes `uname` print only the machine hardware name, such as `x86_64` or `aarch64`.
pub const UNAME_MACHINE_FLAG: &str = "-m";
