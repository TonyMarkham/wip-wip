use common::RepoUrl;
use proto::{CredentialsNeeded, CredentialsReason};

use std::{
    fmt::{Display, Formatter, Result as FormatResult},
    path::Path,
};

/// Stands in for the agent's place when the server had nowhere to look.
const NO_AGENT_PLACE: &str = "(nowhere: the server has no SSH_AUTH_SOCK)";

/// Why the server couldn't sign in to a remote. Its `Display` says why and
/// what fixes it.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct SignInProblem<'a> {
    url: &'a RepoUrl,
    needed: CredentialsNeeded,
    /// This shell's `SSH_AUTH_SOCK`, to spot a server started before the
    /// agent it should use.
    shell_agent: Option<&'a Path>,
}

impl<'a> SignInProblem<'a> {
    /// The server's `needed` answer for `url`, seen from a shell whose agent
    /// is at `shell_agent`.
    #[must_use]
    pub(crate) fn new(
        url: &'a RepoUrl,
        needed: CredentialsNeeded,
        shell_agent: Option<&'a Path>,
    ) -> Self {
        Self {
            url,
            needed,
            shell_agent,
        }
    }

    /// True when sending a login can fix it: only an HTTPS remote takes one.
    #[must_use]
    pub(crate) fn wants_login(&self) -> bool {
        match self.needed.reason() {
            CredentialsReason::NoLogin
            | CredentialsReason::SentLoginRefused
            | CredentialsReason::SavedLoginRefused => true,
            CredentialsReason::NoSshAgent
            | CredentialsReason::SshAgentEmpty
            | CredentialsReason::SshKeysRefused
            | CredentialsReason::SshAgentUnreadable
            | CredentialsReason::Unspecified => false,
        }
    }
}

impl Display for SignInProblem<'_> {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> FormatResult {
        let url = self.url;
        let server_agent = self.needed.ssh_agent.as_deref();
        let agent = server_agent.unwrap_or(NO_AGENT_PLACE);
        match self.needed.reason() {
            CredentialsReason::NoLogin => write!(
                formatter,
                "{url} needs a login, and git's credential helper has none saved"
            ),
            CredentialsReason::SentLoginRefused => write!(formatter, "{url} refused that login"),
            CredentialsReason::SavedLoginRefused => write!(
                formatter,
                "{url} refused the login git's credential helper saved"
            ),
            CredentialsReason::NoSshAgent => match self.shell_agent {
                Some(shell) if server_agent.map(Path::new) != Some(shell) => write!(
                    formatter,
                    "the server found no SSH agent at {agent}, but this shell's agent is at {}: \
                     the server was started before it, so stop wip-wip-server and run this again",
                    shell.display()
                ),
                Some(_) | None => write!(
                    formatter,
                    "no SSH agent answered at {agent}: start one and load your key with ssh-add, \
                     then stop wip-wip-server so the next request starts one that sees it"
                ),
            },
            CredentialsReason::SshAgentEmpty => write!(
                formatter,
                "the SSH agent at {agent} holds no keys: load yours with ssh-add"
            ),
            CredentialsReason::SshKeysRefused => write!(
                formatter,
                "{url} refused every key in the SSH agent at {agent}: register your public key \
                 with the remote, for GitHub with gh ssh-key add"
            ),
            CredentialsReason::SshAgentUnreadable => write!(
                formatter,
                "something answered at {agent}, but not with a list of keys as an SSH agent would"
            ),
            CredentialsReason::Unspecified => write!(
                formatter,
                "{url} needs credentials for a reason this client doesn't know: update the client"
            ),
        }
    }
}
