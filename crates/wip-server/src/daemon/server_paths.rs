use crate::{WipServerError, WipServerResult};

// ---------------------------------------------------------------------------------------------- //

use std::{
    env,
    path::{Path, PathBuf},
};

/// The file name of the server's Unix socket, in the folder that holds the binary.
const SOCKET_FILE_NAME: &str = "wip-server.sock";

/// The file name of the server's log, in the folder that holds the binary.
const LOG_FILE_NAME: &str = "wip-server.log";

/// Where the running binary, its socket and its log are.
///
/// The socket and log sit next to the binary. The client installs each different build of the
/// server into its own folder, so a new build never connects to a server started from an old one.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct ServerPaths {
    exe: PathBuf,
    socket: PathBuf,
    log: PathBuf,
}

impl ServerPaths {
    /// Finds the paths from the location of the running binary.
    pub(crate) fn from_current_exe() -> WipServerResult<Self> {
        let exe = env::current_exe().map_err(|e| {
            WipServerError::io(format!(
                "failed to find the path of the running binary: {e}"
            ))
        })?;
        let socket = exe.with_file_name(SOCKET_FILE_NAME);
        let log = exe.with_file_name(LOG_FILE_NAME);
        Ok(Self { exe, socket, log })
    }

    /// The running binary.
    pub(crate) fn exe(&self) -> &Path {
        &self.exe
    }

    /// The server's Unix socket.
    pub(crate) fn socket(&self) -> &Path {
        &self.socket
    }

    /// The server's log, which receives its stderr.
    pub(crate) fn log(&self) -> &Path {
        &self.log
    }
}
