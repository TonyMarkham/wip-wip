/// Converts a Windows path to the path of the same file inside the distro.
pub const WSLPATH: &str = "wslpath";

/// Makes `wslpath` convert a Windows path to a Linux path.
pub const WSLPATH_TO_LINUX_FLAG: &str = "-u";

/// The prefix `std::fs::canonicalize` puts on Windows paths. `wslpath` does not understand it.
pub const VERBATIM_PREFIX: &str = r"\\?\";

/// The shell that runs [`INSTALL_SCRIPT`].
pub const SH: &str = "sh";

/// Makes `sh` run the script given as its next argument.
pub const SH_COMMAND_FLAG: &str = "-c";

/// Copies `$1` to `$2`, creating `$2`'s folder first. The file is copied to a temporary name,
/// made executable and then renamed, so `$2` never exists half written.
pub const INSTALL_SCRIPT: &str = r#"set -e; mkdir -p "$(dirname "$2")"; cp -f "$1" "$2.tmp"; chmod 755 "$2.tmp"; mv -f "$2.tmp" "$2""#;

/// The name [`INSTALL_SCRIPT`] runs under (its `$0`), shown in its error messages.
pub const INSTALL_SCRIPT_NAME: &str = "wip-install";

/// Checks a file's properties through its exit code.
pub const TEST: &str = "test";

/// Makes `test` check that a file exists and is executable.
pub const TEST_EXECUTABLE_FLAG: &str = "-x";

/// The server subcommand that relays stdio to the server's Unix socket. It must match the
/// `proxy` subcommand of `wip-server`.
pub const PROXY_SUBCOMMAND: &str = "proxy";

/// Lists the installed distros.
pub const LIST_FLAG: &str = "--list";

/// Prints only the distro names, one per line, with no header and no default marker.
pub const QUIET_FLAG: &str = "--quiet";

/// The WSL launcher, found on `PATH`.
pub const WSL_EXE: &str = "wsl.exe";

/// Selects the distro a command runs in.
pub const DISTRIBUTION_FLAG: &str = "--distribution";

/// Sets the working directory the command starts in.
pub const CD_FLAG: &str = "--cd";

/// The working directory every distro command starts in: the user's home. `wsl.exe` expands `~`
/// itself, so relative paths given to distro commands are relative to the home folder.
pub const HOME_DIR: &str = "~";

/// Runs the program directly, without a shell, so arguments reach it unchanged.
pub const EXEC_FLAG: &str = "--exec";

/// The environment variable that makes `wsl.exe` write its own output as UTF-8 instead of
/// UTF-16. It is removed so `wsl.exe --list` always writes UTF-16.
pub const WSL_UTF8_VAR: &str = "WSL_UTF8";

/// The byte order mark that may start UTF-16 text. It is not part of the text.
pub const BYTE_ORDER_MARK: char = '\u{feff}';

/// The exit code with which `test` answers yes.
pub const TEST_TRUE_CODE: i32 = 0;

/// The exit code with which `test` answers no.
pub const TEST_FALSE_CODE: i32 = 1;
