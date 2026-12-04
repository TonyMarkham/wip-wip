use crate::credentials::agent::AgentStatus;

use std::{
    io,
    path::{Path, PathBuf},
};

/// Names the agent's socket, or on Windows its pipe. OpenSSH and libssh2
/// both read it.
const AUTH_SOCK_VARIABLE: &str = "SSH_AUTH_SOCK";
/// Where Windows' OpenSSH agent listens. libssh2 looks here when
/// `SSH_AUTH_SOCK` isn't set (libssh2's `agent_connect_openssh`).
#[cfg(windows)]
const WINDOWS_AGENT_PIPE: &str = r"\\.\pipe\openssh-ssh-agent";

/// Where the SSH agent should be: the same place libssh2 looks when it
/// signs in.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct SshAgent {
    path: PathBuf,
}

impl SshAgent {
    /// `SSH_AUTH_SOCK` from this process's environment. On Windows, the
    /// OpenSSH agent's pipe when that isn't set. `None` when there is
    /// nowhere to look, which happens only on Unix.
    #[must_use]
    pub(crate) fn find() -> Option<Self> {
        let path = std::env::var_os(AUTH_SOCK_VARIABLE)
            .filter(|value| !value.is_empty())
            .map(PathBuf::from);
        #[cfg(windows)]
        let path = path.or_else(|| Some(PathBuf::from(WINDOWS_AGENT_PIPE)));
        path.map(|path| Self { path })
    }

    /// Where the agent should be.
    #[must_use]
    pub(crate) fn into_path(self) -> PathBuf {
        self.path
    }

    /// Connects and asks which keys the agent holds. Blocks until the agent
    /// answers, as libssh2 does when it signs in with the same agent.
    #[must_use]
    pub(crate) fn status(&self) -> AgentStatus {
        match connect(&self.path) {
            Ok(mut stream) => AgentStatus::ask(&mut stream),
            Err(e) => {
                tracing::debug!(error = %e, path = %self.path.display(), "no SSH agent answered");
                AgentStatus::Unreachable
            }
        }
    }
}

#[cfg(unix)]
fn connect(path: &Path) -> io::Result<std::os::unix::net::UnixStream> {
    std::os::unix::net::UnixStream::connect(path)
}

/// A named pipe opens like a file.
#[cfg(windows)]
fn connect(path: &Path) -> io::Result<std::fs::File> {
    std::fs::OpenOptions::new()
        .read(true)
        .write(true)
        .open(path)
}
