use crate::{
    DistroName, ProxyStream, WipTransportError, WipTransportResult, wsl_command::WslCommand,
};

// ---------------------------------------------------------------------------------------------- //

use std::{fs, path::Path};

/// Converts a Windows path to the path of the same file inside the distro.
const WSLPATH: &str = "wslpath";

/// Makes `wslpath` convert a Windows path to a Linux path.
const WSLPATH_TO_LINUX_FLAG: &str = "-u";

/// The prefix `std::fs::canonicalize` puts on Windows paths. `wslpath` does not understand it.
const VERBATIM_PREFIX: &str = r"\\?\";

/// The shell that runs [`INSTALL_SCRIPT`].
const SH: &str = "sh";

/// Makes `sh` run the script given as its next argument.
const SH_COMMAND_FLAG: &str = "-c";

/// Copies `$1` to `$2`, creating `$2`'s folder first. The file is copied to a temporary name,
/// made executable and then renamed, so `$2` never exists half written.
const INSTALL_SCRIPT: &str = r#"set -e; mkdir -p "$(dirname "$2")"; cp -f "$1" "$2.tmp"; chmod 755 "$2.tmp"; mv -f "$2.tmp" "$2""#;

/// The name [`INSTALL_SCRIPT`] runs under (its `$0`), shown in its error messages.
const INSTALL_SCRIPT_NAME: &str = "wip-install";

/// Checks a file's properties through its exit code.
const TEST: &str = "test";

/// Makes `test` check that a file exists and is executable.
const TEST_EXECUTABLE_FLAG: &str = "-x";

/// The server subcommand that relays stdio to the server's Unix socket. It must match the
/// `proxy` subcommand of `wip-server`.
const PROXY_SUBCOMMAND: &str = "proxy";

/// One WSL distro, reached through `wsl.exe`.
///
/// Every command starts in the user's home folder, so a relative path given to any method here is
/// relative to the home folder.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Distro {
    name: DistroName,
}

impl Distro {
    /// The distro called `name`. Whether it is installed is not checked here: see
    /// [`InstalledDistros`](crate::InstalledDistros).
    pub const fn new(name: DistroName) -> Self {
        Self { name }
    }

    /// The distro's name.
    pub const fn name(&self) -> &DistroName {
        &self.name
    }

    /// Runs `program` with `args` in the distro, without a shell, and returns its stdout with
    /// surrounding whitespace removed.
    ///
    /// # Errors
    ///
    /// Returns [`WipTransportError::Io`] when `wsl.exe` cannot be run,
    /// [`WipTransportError::Command`] when the program fails, and [`WipTransportError::Decode`]
    /// when its output is not UTF-8.
    pub fn run(&self, program: &str, args: &[&str]) -> WipTransportResult<String> {
        args.iter()
            .fold(
                WslCommand::in_distro(&self.name, program),
                |command, arg| command.arg(arg),
            )
            .run_for_utf8()
    }

    /// Whether `path` exists in the distro and is executable.
    ///
    /// # Errors
    ///
    /// Returns [`WipTransportError::Io`] when `wsl.exe` cannot be run, and
    /// [`WipTransportError::Command`] when `wsl.exe` or `test` fails for any reason other than
    /// answering no.
    pub fn is_executable(&self, path: &str) -> WipTransportResult<bool> {
        WslCommand::in_distro(&self.name, TEST)
            .arg(TEST_EXECUTABLE_FLAG)
            .arg(path)
            .run_test()
    }

    /// Copies the Windows file `source` into the distro at `destination`, creating its folder and
    /// making it executable. The distro reads `source` through its Windows drive mount, found
    /// with `wslpath`.
    ///
    /// # Errors
    ///
    /// Returns [`WipTransportError::Io`] when `source` cannot be found or `wsl.exe` cannot be
    /// run, [`WipTransportError::Path`] when `source` is not valid Unicode, and
    /// [`WipTransportError::Command`] when converting the path or copying fails in the distro.
    pub fn copy_file_in(&self, source: &Path, destination: &str) -> WipTransportResult<()> {
        let source = self.to_linux_path(source)?;
        tracing::info!(distro = %self.name, %source, destination, "copying into the distro");
        WslCommand::in_distro(&self.name, SH)
            .arg(SH_COMMAND_FLAG)
            .arg(INSTALL_SCRIPT)
            .arg(INSTALL_SCRIPT_NAME)
            .arg(&source)
            .arg(destination)
            .run_for_utf8()
            .map(drop)
    }

    /// Starts `server_path proxy` in the distro and returns its stdin and stdout as one byte
    /// stream. The proxy's stderr is shared with this process.
    ///
    /// # Errors
    ///
    /// Returns [`WipTransportError::Io`] when `wsl.exe` cannot be started or its pipes are
    /// missing.
    pub fn spawn_proxy(&self, server_path: &str) -> WipTransportResult<ProxyStream> {
        let child = WslCommand::in_distro(&self.name, server_path)
            .arg(PROXY_SUBCOMMAND)
            .spawn_piped()?;
        ProxyStream::new(child)
    }

    /// The path inside the distro of the Windows file `path`.
    fn to_linux_path(&self, path: &Path) -> WipTransportResult<String> {
        let path = fs::canonicalize(path).map_err(|e| {
            WipTransportError::io(format!("failed to find {}: {e}", path.display()))
        })?;
        let path = path.to_str().ok_or_else(|| {
            WipTransportError::path(format!(
                "failed to pass {} to wslpath: it is not valid Unicode",
                path.display()
            ))
        })?;
        // `wslpath` takes forward slashes, and does not understand the verbatim prefix.
        let path = path
            .strip_prefix(VERBATIM_PREFIX)
            .unwrap_or(path)
            .replace('\\', "/");
        self.run(WSLPATH, &[WSLPATH_TO_LINUX_FLAG, &path])
    }
}
