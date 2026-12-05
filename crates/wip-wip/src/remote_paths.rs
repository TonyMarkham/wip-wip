use crate::error::{Error, Result};

/// The install directory, relative to the user's home in the distro.
const REMOTE_DIR: &str = ".local/share/wip-wip";

/// File name of the server binary. Also its process name in
/// `/proc/<pid>/comm`, which keeps only the first 15 bytes (proc(5)), so it
/// must stay within 15 bytes.
pub(crate) const BINARY_NAME: &str = "wip-wip-server";

const SOCKET_NAME: &str = "server.sock";
const PID_FILE_NAME: &str = "server.pid";
const LOG_FILE_NAME: &str = "server.log";

/// Absolute paths of the server's files in the distro. They are POSIX
/// paths, so they are kept as strings rather than Windows `PathBuf`s.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct RemotePaths {
    pub(crate) dir: String,
    pub(crate) binary: String,
    pub(crate) socket: String,
    pub(crate) pid_file: String,
    pub(crate) log_file: String,
}

impl RemotePaths {
    /// The paths under `home`, the user's absolute home directory.
    pub(crate) fn under_home(home: &str) -> Result<Self> {
        let home = home.trim().trim_end_matches('/');
        if !home.starts_with('/') {
            return Err(Error::remote(format!(
                "home directory {home:?} is not an absolute path"
            )));
        }
        let dir = format!("{home}/{REMOTE_DIR}");
        Ok(Self {
            binary: format!("{dir}/{BINARY_NAME}"),
            socket: format!("{dir}/{SOCKET_NAME}"),
            pid_file: format!("{dir}/{PID_FILE_NAME}"),
            log_file: format!("{dir}/{LOG_FILE_NAME}"),
            dir,
        })
    }
}
