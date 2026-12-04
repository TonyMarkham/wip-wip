use std::path::PathBuf;

/// Why signing in gave up: the remote wants credentials this crate could
/// not supply. Not an error: the caller can ask the user for a login, or
/// say how to fix the SSH agent, and try again.
///
/// Each variant carries only what is known in that case: an SSH agent's
/// location only for SSH, and for certain once an agent has answered.
///
/// Not `#[non_exhaustive]`: the server maps every variant to the wire
/// format, so a new one fails to compile until it has a wire value.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CredentialsNeeded {
    /// HTTPS: no login was given, and git's credential helper had none.
    NoLogin,
    /// HTTPS: the remote refused the login the caller gave.
    SentLoginRefused,
    /// HTTPS: the remote refused the login git's credential helper saved.
    SavedLoginRefused,
    /// SSH: nothing answered where the SSH agent should be.
    NoSshAgent {
        /// Where the agent was looked for, or `None` when there was nowhere
        /// to look (no `SSH_AUTH_SOCK` on Unix).
        agent: Option<PathBuf>,
    },
    /// SSH: the SSH agent holds no keys.
    SshAgentEmpty {
        /// Where the agent answered.
        agent: PathBuf,
    },
    /// SSH: the remote refused every key in the SSH agent.
    SshKeysRefused {
        /// Where the agent answered.
        agent: PathBuf,
    },
    /// SSH: something answered where the agent should be, but not with a
    /// list of keys.
    SshAgentUnreadable {
        /// Where the answer came from.
        agent: PathBuf,
    },
}
