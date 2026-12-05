use std::time::Duration;

/// The number of hex digits in a `u64`, so every build id has the same width.
pub const BUILD_ID_HEX_DIGITS: usize = 16;

/// The folder, relative to the distro user's home, that holds one folder per installed build.
pub const INSTALL_ROOT: &str = ".local/share/wip-wip/server";

/// The folder, relative to the distro user's home, that holds one log folder per installed build.
pub const LOG_ROOT: &str = ".local/state/wip-wip/server";

/// The environment variable that holds the distro user's home folder.
pub const HOME_VAR: &str = "HOME";

/// The environment variable that holds the user's runtime folder, for files that only matter
/// while the server runs.
pub const RUNTIME_DIR_VAR: &str = "XDG_RUNTIME_DIR";

/// The folder, relative to the runtime folder, that holds one socket folder per installed build.
pub const RUNTIME_ROOT: &str = "wip-wip/server";

/// The sticky bit. On a file in the runtime folder, it stops periodic clean-up from removing it.
pub const STICKY_BIT: u32 = 0o1000;

/// The server binary's file name, locally and in the distro.
pub const SERVER_BINARY_NAME: &str = "wip-server";

/// The target the server is cross-compiled for. musl links it statically, so it runs in any
/// x86_64 distro.
pub const WSL_SERVER_TARGET: &str = "x86_64-unknown-linux-musl";

/// The version of this server binary, reported by the /health route.
pub const SERVER_VERSION: &str = env!("CARGO_PKG_VERSION");

/// The subcommand that runs the server. It must match [`Command::Serve`](crate::args::Command).
pub const SERVE_SUBCOMMAND: &str = "serve";

/// How long to wait for a newly started server to accept connections.
pub const START_TIMEOUT: Duration = Duration::from_secs(5);

/// How long to wait between attempts to connect to a newly started server.
pub const POLL_INTERVAL: Duration = Duration::from_millis(50);

/// The process group id that makes a child the leader of a new process group of its own.
pub const NEW_PROCESS_GROUP: i32 = 0;

/// The name of each connection's thread, shown in panics and debuggers.
pub const CONNECTION_THREAD_NAME: &str = "wip-server-connection";

/// The file name of the server's Unix socket, in its build's folder under [`RUNTIME_ROOT`].
pub const SOCKET_FILE_NAME: &str = "wip-server.sock";

/// The file name of the server's log, in its build's folder under [`LOG_ROOT`].
pub const LOG_FILE_NAME: &str = "wip-server.log";
