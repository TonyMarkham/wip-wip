use crate::agent::AgentStatus;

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

/// Where the server looks for the SSH agent: the same place libssh2 looks
/// when it signs in.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct SshAgent {
    /// `None` when there is nowhere to look (no `SSH_AUTH_SOCK` on Unix).
    path: Option<PathBuf>,
}

impl SshAgent {
    /// `SSH_AUTH_SOCK` from the server's environment, which it inherited
    /// from the client that started it. On Windows, the OpenSSH agent's
    /// pipe when that isn't set.
    #[must_use]
    pub(crate) fn find() -> Self {
        let path = std::env::var_os(AUTH_SOCK_VARIABLE)
            .filter(|value| !value.is_empty())
            .map(PathBuf::from);
        #[cfg(windows)]
        let path = path.or_else(|| Some(PathBuf::from(WINDOWS_AGENT_PIPE)));
        Self { path }
    }

    /// Where the agent should be, or `None` when there is nowhere to look.
    #[must_use]
    pub(crate) fn path(&self) -> Option<&Path> {
        self.path.as_deref()
    }

    /// Connects and asks which keys the agent holds. Blocks until the agent
    /// answers, as libssh2 does when it signs in with the same agent.
    #[must_use]
    pub(crate) fn status(&self) -> AgentStatus {
        let Some(path) = &self.path else {
            return AgentStatus::Unreachable;
        };
        match connect(path) {
            Ok(mut stream) => AgentStatus::ask(&mut stream),
            Err(e) => {
                tracing::debug!(error = %e, path = %path.display(), "no SSH agent answered");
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
