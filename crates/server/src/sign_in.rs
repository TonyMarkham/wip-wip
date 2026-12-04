use crate::{
    agent::{AgentStatus, SshAgent},
    cancel_on_drop::CANCELLED_MESSAGE,
};

use common::Transport;
use proto::{CredentialsNeeded, CredentialsReason, Login};

use git2::{Config, Cred, CredentialType, ErrorClass, ErrorCode};
use std::{
    cell::Cell,
    sync::atomic::{AtomicBool, Ordering},
};

/// What libgit2 reports when the callback gives up for lack of credentials.
/// The caller reads [`SignIn::needed`] instead of this message.
const NEEDED_MESSAGE: &str = "the remote needs credentials the server could not supply";

/// Answers libgit2's requests for credentials during one connection, and
/// remembers why it gave up so the caller can answer `CredentialsNeeded`
/// instead of failing.
///
/// libgit2 asks again each time the remote refuses what it got. This offers
/// one credential, and gives up on the second request:
///
/// - HTTPS: the request's login when it sent one, otherwise what git's
///   credential helper saved for the URL.
/// - SSH: the keys in the SSH agent, as the user the URL names. On giving up
///   it asks the agent itself why, since libgit2 can't say.
///
/// Not `Debug`: `Cell` only shows `Copy` values, and `CredentialsNeeded`
/// isn't one.
pub(crate) struct SignIn<'a> {
    transport: Transport,
    login: Option<&'a Login>,
    cancelled: &'a AtomicBool,
    /// Set by the first request, so the second one gives up.
    asked: Cell<bool>,
    /// Why it gave up, once it has.
    needed: Cell<Option<CredentialsNeeded>>,
}

impl<'a> SignIn<'a> {
    /// Signs in over `transport`, offering `login` to an HTTPS remote when
    /// given. Stops at the next request once `cancelled` is set.
    #[must_use]
    pub(crate) fn new(
        transport: Transport,
        login: Option<&'a Login>,
        cancelled: &'a AtomicBool,
    ) -> Self {
        Self {
            transport,
            login,
            cancelled,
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
    /// A `git2::Error` that stops the connection: when the request is
    /// cancelled, when the remote wants a kind of credential this transport
    /// never offers, when git's config can't be read, and when it gives up,
    /// which [`SignIn::needed`] then reports.
    pub(crate) fn answer(
        &self,
        url: &str,
        username: Option<&str>,
        allowed: CredentialType,
    ) -> Result<Cred, git2::Error> {
        if self.cancelled.load(Ordering::Relaxed) {
            return Err(git2::Error::from_str(CANCELLED_MESSAGE));
        }
        let first = !self.asked.replace(true);
        match self.transport {
            Transport::Https => self.answer_https(first, url, username, allowed),
            Transport::Ssh => self.answer_ssh(first, username, allowed),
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
            let reason = if self.login.is_some() {
                CredentialsReason::SentLoginRefused
            } else {
                CredentialsReason::SavedLoginRefused
            };
            return Err(self.give_up(reason, None));
        }
        if let Some(login) = self.login {
            return Cred::userpass_plaintext(&login.username, &login.password);
        }
        // The system, global and XDG git config: where credential.helper is set.
        let config = Config::open_default()?;
        Cred::credential_helper(&config, url, username).map_err(|e| {
            tracing::debug!(error = %e.message(), "git's credential helper had no login");
            self.give_up(CredentialsReason::NoLogin, None)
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
            let agent = SshAgent::find();
            let reason = match agent.status() {
                AgentStatus::Unreachable => CredentialsReason::NoSshAgent,
                AgentStatus::NoKeys => CredentialsReason::SshAgentEmpty,
                AgentStatus::HasKeys => CredentialsReason::SshKeysRefused,
                AgentStatus::Unreadable => CredentialsReason::SshAgentUnreadable,
            };
            let place = agent.path().map(|path| path.display().to_string());
            return Err(self.give_up(reason, place));
        }
        let username =
            username.ok_or_else(|| git2::Error::from_str("the URL names no user to sign in as"))?;
        Cred::ssh_key_from_agent(username)
    }

    /// Records why it gave up, and the error that stops libgit2 asking again.
    fn give_up(&self, reason: CredentialsReason, ssh_agent: Option<String>) -> git2::Error {
        self.needed.set(Some(CredentialsNeeded {
            reason: reason.into(),
            ssh_agent,
        }));
        git2::Error::new(ErrorCode::Auth, ErrorClass::Callback, NEEDED_MESSAGE)
    }
}
