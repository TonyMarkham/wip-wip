use crate::{Detached, Login, remote::RemoteAccess};

use common::RepoUrl;

use std::{borrow::Cow, sync::atomic::AtomicBool};

/// The cancel flag of a remote nobody asked to be able to cancel: never set.
static NEVER_CANCELLED: AtomicBool = AtomicBool::new(false);

/// A remote repository to run an operation against, set up step by step.
///
/// `L` is where the remote comes from, and decides what can run against it:
///
/// - [`Detached`], from [`Remote::detached`]: a URL alone. It can list its
///   branches.
/// - [`InRepo`](crate::InRepo), from [`Repo::remote`](crate::Repo::remote):
///   a local repository's remote. It can also be fetched into that
///   repository.
///
/// Calling an operation the remote can't run fails to compile.
///
/// By default it offers no login and can't be cancelled.
///
/// # Examples
///
/// ```no_run
/// # fn main() -> Result<(), Box<dyn std::error::Error>> {
/// use git_ops::{Remote, RemoteOutcome};
///
/// let url = "https://github.com/TonyMarkham/wip-wip.git".parse()?;
/// if let RemoteOutcome::Done(branches) = Remote::detached(&url).branches()? {
///     for branch in branches {
///         println!("{} {}", branch.commit, branch.name);
///     }
/// }
/// # Ok(())
/// # }
/// ```
#[derive(Debug)]
#[must_use]
pub struct Remote<'a, L> {
    url: Cow<'a, RepoUrl>,
    location: L,
    login: Option<&'a Login>,
    cancelled: &'a AtomicBool,
}

impl<'a> Remote<'a, Detached> {
    /// The remote at `url`, with no local repository, as
    /// `git ls-remote <url>` uses it.
    pub fn detached(url: &'a RepoUrl) -> Self {
        Self::new(Cow::Borrowed(url), Detached)
    }
}

impl<'a, L> Remote<'a, L> {
    pub(crate) fn new(url: Cow<'a, RepoUrl>, location: L) -> Self {
        Self {
            url,
            location,
            login: None,
            cancelled: &NEVER_CANCELLED,
        }
    }

    /// Offers `login` to an HTTPS remote, instead of what git's credential
    /// helper saved. `None` keeps the credential helper.
    pub fn login(mut self, login: impl Into<Option<&'a Login>>) -> Self {
        self.login = login.into();
        self
    }

    /// Stops the operation at libgit2's next callback once `cancelled` is
    /// set.
    pub fn cancelled_by(mut self, cancelled: &'a AtomicBool) -> Self {
        self.cancelled = cancelled;
        self
    }

    /// Where the remote is.
    #[must_use]
    pub fn url(&self) -> &RepoUrl {
        &self.url
    }

    /// Where the remote comes from.
    #[must_use]
    pub(crate) fn location(&self) -> &L {
        &self.location
    }

    /// Sign-in, certificate check and cancellation for one operation.
    #[must_use]
    pub(crate) fn access(&self) -> RemoteAccess<'_> {
        RemoteAccess::new(&self.url, self.login, self.cancelled)
    }
}
