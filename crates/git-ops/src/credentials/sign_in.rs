use crate::{
    CredentialsNeeded, Login,
    credentials::agent::{AgentStatus, SshAgent},
    remote::CancelFlag,
};

use common::Transport;

use git2::{Config, Cred, CredentialType, ErrorClass, ErrorCode};
use std::cell::Cell;

/// What libgit2 reports when the callback gives up for lack of credentials.
/// The caller reads [`SignIn::needed`] instead of this message.
const NEEDED_MESSAGE: &str = "the remote needs credentials that could not be supplied";

/// Answers libgit2's requests for credentials during one connection, and
/// remembers why it gave up so the caller can answer `CredentialsNeeded`
/// instead of failing.
///
/// libgit2 asks again each time the remote refuses what it got. This offers
/// one credential, and gives up on the second request:
///
/// - HTTPS: the caller's login when it gave one, otherwise what git's
///   credential helper saved for the URL.
/// - SSH: the keys in the SSH agent, as the user the URL names. On giving up
///   it asks the agent itself why, since libgit2 can't say.
///
/// Not `Debug`: `Cell` only shows `Copy` values, and `CredentialsNeeded`
/// isn't one.
pub(crate) struct SignIn<'a> {
    transport: Transport,
    login: Option<&'a Login>,
    cancel: CancelFlag<'a>,
    /// Set by the first request, so the second one gives up.
    asked: Cell<bool>,
    /// Why it gave up, once it has.
    needed: Cell<Option<CredentialsNeeded>>,
}

impl<'a> SignIn<'a> {
    /// Signs in over `transport`, offering `login` to an HTTPS remote when
    /// given. Stops at the next request once `cancel` is set.
    #[must_use]
    pub(crate) fn new(
        transport: Transport,
        login: Option<&'a Login>,
        cancel: CancelFlag<'a>,
    ) -> Self {
        Self {
            transport,
            login,
            cancel,
            asked: Cell::new(false),
            needed: Cell::new(None),
        }
    }

    /// libgit2's credentials callback: `url` is the remote's URL, `username`
    /// the user it names, and `allowed` the kinds of credential the remote
    /// takes.
    ///
    /// # Errors
    ///
    /// A `git2::Error` that stops the connection: when the work is
    /// cancelled, when the remote wants a kind of credential this transport
    /// never offers, when git's config can't be read, and when it gives up,
    /// which [`SignIn::needed`] then reports.
    pub(crate) fn answer(
        &self,
        url: &str,
        username: Option<&str>,
        allowed: CredentialType,
    ) -> Result<Cred, git2::Error> {
        self.cancel.check()?;
        let first = !self.asked.replace(true);
        match self.transport {
            Transport::Https => self.answer_https(first, url, username, allowed),
            Transport::Ssh => self.answer_ssh(first, username, allowed),
            Transport::Local => Err(git2::Error::from_str(
                "a local repository asked for credentials, which it never needs",
            )),
        }
    }

    /// Why it gave up, or `None` when it didn't. Taken: a second call
    /// returns `None`.
    #[must_use]
    pub(crate) fn needed(&self) -> Option<CredentialsNeeded> {
        self.needed.take()
    }

    fn answer_https(
        &self,
        first: bool,
        url: &str,
        username: Option<&str>,
        allowed: CredentialType,
    ) -> Result<Cred, git2::Error> {
        if !allowed.contains(CredentialType::USER_PASS_PLAINTEXT) {
            return Err(git2::Error::from_str(
                "the remote asked for credentials other than a user name and password",
            ));
        }
        if !first {
            let needed = if self.login.is_some() {
                CredentialsNeeded::SentLoginRefused
            } else {
                CredentialsNeeded::SavedLoginRefused
            };
            return Err(self.give_up(needed));
        }
        if let Some(login) = self.login {
            return Cred::userpass_plaintext(login.username(), login.password());
        }
        // The system, global and XDG git config: where credential.helper is set.
        let config = Config::open_default()?;
        Cred::credential_helper(&config, url, username).map_err(|e| {
            tracing::debug!(error = %e.message(), "git's credential helper had no login");
            self.give_up(CredentialsNeeded::NoLogin)
        })
    }

    fn answer_ssh(
        &self,
        first: bool,
        username: Option<&str>,
        allowed: CredentialType,
    ) -> Result<Cred, git2::Error> {
        if !allowed.contains(CredentialType::SSH_KEY) {
            return Err(git2::Error::from_str(
                "the remote asked for credentials other than an SSH key",
            ));
        }
        if !first {
            return Err(self.give_up(ssh_agent_trouble()));
        }
        let username =
            username.ok_or_else(|| git2::Error::from_str("the URL names no user to sign in as"))?;
        Cred::ssh_key_from_agent(username)
    }

    /// Records why it gave up, and the error that stops libgit2 asking again.
    fn give_up(&self, needed: CredentialsNeeded) -> git2::Error {
        self.needed.set(Some(needed));
        git2::Error::new(ErrorCode::Auth, ErrorClass::Callback, NEEDED_MESSAGE)
    }
}

/// Asks the SSH agent itself why the remote refused, since libgit2 reports
/// every agent problem the same way.
fn ssh_agent_trouble() -> CredentialsNeeded {
    let Some(agent) = SshAgent::find() else {
        return CredentialsNeeded::NoSshAgent { agent: None };
    };
    match agent.status() {
        AgentStatus::Unreachable => CredentialsNeeded::NoSshAgent {
            agent: Some(agent.into_path()),
        },
        AgentStatus::NoKeys => CredentialsNeeded::SshAgentEmpty {
            agent: agent.into_path(),
        },
        AgentStatus::HasKeys => CredentialsNeeded::SshKeysRefused {
            agent: agent.into_path(),
        },
        AgentStatus::Unreadable => CredentialsNeeded::SshAgentUnreadable {
            agent: agent.into_path(),
        },
    }
}
