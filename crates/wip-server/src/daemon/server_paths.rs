use crate::{WipServerError, WipServerResult};

use wip_constants::{
    HOME_VAR, LOG_FILE_NAME, LOG_ROOT, RUNTIME_DIR_VAR, RUNTIME_ROOT, SOCKET_FILE_NAME,
};

use std::{
    env,
    path::{Path, PathBuf},
};

/// Where the running binary, its socket and its log are.
///
/// The socket is in a folder named after the build, under [`RUNTIME_ROOT`] in the runtime folder,
/// or next to the binary when there is no runtime folder. The log is in a folder named after the
/// build, under [`LOG_ROOT`]. The client installs each different build of the server into its own
/// folder, so a new build never connects to a server started from an old one.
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
        let build_id = exe.parent().and_then(Path::file_name).ok_or_else(|| {
            WipServerError::io(format!(
                "failed to find the build folder of {}",
                exe.display()
            ))
        })?;
        let socket = match runtime_dir() {
            Some(dir) => dir.join(RUNTIME_ROOT).join(build_id).join(SOCKET_FILE_NAME),
            None => {
                let socket = exe.with_file_name(SOCKET_FILE_NAME);
                tracing::warn!(
                    socket = %socket.display(),
                    "{RUNTIME_DIR_VAR} is not set to an absolute path; using the binary's folder"
                );
                socket
            }
        };
        let home = env::var_os(HOME_VAR).ok_or_else(|| {
            WipServerError::io(format!(
                "failed to find the home folder: {HOME_VAR} is not set"
            ))
        })?;
        let log = PathBuf::from(home)
            .join(LOG_ROOT)
            .join(build_id)
            .join(LOG_FILE_NAME);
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

/// The runtime folder from [`RUNTIME_DIR_VAR`], if it is set to an absolute path. The XDG spec
/// says a relative path is invalid and must be ignored.
fn runtime_dir() -> Option<PathBuf> {
    env::var_os(RUNTIME_DIR_VAR)
        .map(PathBuf::from)
        .filter(|dir| dir.is_absolute())
}
