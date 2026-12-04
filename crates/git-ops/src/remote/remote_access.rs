use crate::{GitError, GitResult, Login, RemoteOutcome, credentials::SignIn, remote::CancelFlag};

use common::RepoUrl;

use git2::{CertificateCheckStatus, RemoteCallbacks};
use std::sync::atomic::AtomicBool;

/// What every operation that talks to a remote shares: signing in, checking
/// the remote's certificate or host key, and stopping once cancelled. An
/// operation hands libgit2 [`RemoteAccess::callbacks`], and when a call to
/// the remote fails it asks [`RemoteAccess::stopped`] before reporting the
/// failure itself.
pub(crate) struct RemoteAccess<'a> {
    url: &'a RepoUrl,
    sign_in: SignIn<'a>,
    cancel: CancelFlag<'a>,
}

impl<'a> RemoteAccess<'a> {
    /// Access to the remote at `url`, signing in over its transport and
    /// offering `login` to an HTTPS remote when given. Stops at the next
    /// callback once `cancelled` is set.
    #[must_use]
    pub(crate) fn new(
        url: &'a RepoUrl,
        login: Option<&'a Login>,
        cancelled: &'a AtomicBool,
    ) -> Self {
        let cancel = CancelFlag::new(cancelled);
        Self {
            url,
            sign_in: SignIn::new(url.transport(), login, cancel),
            cancel,
        }
    }

    /// The callbacks to hand libgit2 for one connection.
    #[must_use]
    pub(crate) fn callbacks(&self) -> RemoteCallbacks<'_> {
        let mut callbacks = RemoteCallbacks::new();
        callbacks.credentials(|url, username, allowed| self.sign_in.answer(url, username, allowed));
        let cancel = self.cancel;
        // Passthrough leaves the check to libgit2: over SSH it compares the
        // host key against ~/.ssh/known_hosts, over HTTPS it validates the
        // TLS certificate against the system's trusted roots. Either way it
        // refuses a host it can't verify.
        callbacks.certificate_check(move |_cert, _host| {
            cancel.check()?;
            Ok(CertificateCheckStatus::CertificatePassthrough)
        });
        // Fires while objects are received. Returning false stops the
        // transfer, so a fetch or clone stops part-way once cancelled.
        callbacks.transfer_progress(move |_progress| !cancel.is_set());
        callbacks
    }

    /// Fails with `Cancelled` when the flag is already set, so an operation
    /// that was cancelled before it started doesn't connect at all.
    ///
    /// # Errors
    ///
    /// [`GitError::Cancelled`] when the flag is set.
    #[track_caller]
    pub(crate) fn check_cancelled(&self) -> GitResult<()> {
        if self.cancel.is_set() {
            return Err(self.cancelled());
        }
        Ok(())
    }

    /// After a call to the remote failed: what it ends with when the cause
    /// was on this side, or `None` when the remote failed and the caller
    /// reports the libgit2 error itself.
    ///
    /// Cancellation wins over missing credentials: once the caller has
    /// asked to stop, nobody is waiting to supply them.
    #[must_use]
    #[track_caller]
    pub(crate) fn stopped<T>(&self) -> Option<GitResult<RemoteOutcome<T>>> {
        if self.cancel.is_set() {
            return Some(Err(self.cancelled()));
        }
        self.sign_in
            .needed()
            .map(|needed| Ok(RemoteOutcome::CredentialsNeeded(needed)))
    }

    #[track_caller]
    fn cancelled(&self) -> GitError {
        GitError::cancelled(format!("the git work on {} was cancelled", self.url))
    }
}
