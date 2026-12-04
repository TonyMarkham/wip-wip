use crate::{
    FetchSummary, GitError, GitResult, InRepo, RefChange, RefName, RefUpdate, Remote,
    RemoteOutcome, error::Git2Message,
};

use common::RepoUrl;

use git2::{FetchOptions, Oid};

/// No refspecs of the caller's: the remote's configured ones apply, as with
/// a plain `git fetch <remote>`.
const CONFIGURED_REFSPECS: &[&str] = &[];

impl Remote<'_, InRepo<'_>> {
    /// Fetches from the remote into its repository, like
    /// `git fetch <remote>`: the remote's configured refspecs, and git's
    /// defaults for tags and pruning (tags that point into what was fetched,
    /// no pruning).
    ///
    /// Signs in as [`Remote::branches`] does. When the remote wants
    /// credentials that can't be supplied, the outcome is
    /// [`RemoteOutcome::CredentialsNeeded`], not an error.
    ///
    /// Blocks until the fetch finishes. Stops early once the
    /// [`Remote::cancelled_by`] flag is set: while connecting and signing in,
    /// and while objects are being received. A ref libgit2 reports with a
    /// name git wouldn't accept is left out of the summary and logged.
    ///
    /// # Errors
    ///
    /// - [`GitError::Cancelled`] when the flag was set before the call or
    ///   during it.
    /// - [`GitError::FindRemote`] when the repository no longer has the
    ///   remote.
    /// - [`GitError::Fetch`] when the remote can't be reached, refuses for a
    ///   reason other than missing credentials, or the repository can't be
    ///   written.
    pub fn fetch(self) -> GitResult<RemoteOutcome<FetchSummary>> {
        let url = self.url();
        let location = self.location();
        let access = self.access();
        access.check_cancelled()?;
        let mut remote = location.repo().find_remote(location.name())?;
        let mut reported = Vec::new();
        let fetched = {
            let mut callbacks = access.callbacks();
            callbacks.update_tips(|name, old, new| {
                reported.push((name.to_owned(), old, new));
                true
            });
            let mut options = FetchOptions::new();
            options.remote_callbacks(callbacks);
            remote.fetch(CONFIGURED_REFSPECS, Some(&mut options), None)
        };
        if let Err(e) = fetched {
            if let Some(stopped) = access.stopped() {
                return stopped;
            }
            return Err(GitError::fetch(format!(
                "failed to fetch {} ({url}) into the repository at {}: {}",
                location.name(),
                location.repo().path(),
                Git2Message(&e)
            )));
        }
        let updates = reported
            .into_iter()
            .filter_map(|(name, old, new)| ref_update(url, &name, old, new))
            .collect();
        Ok(RemoteOutcome::Done(FetchSummary { updates }))
    }
}

/// One update libgit2 reported, in this crate's terms. Left out, and
/// logged, when the ref's name isn't one git would accept, or no object is
/// named on either side.
fn ref_update(url: &RepoUrl, name: &str, old: Oid, new: Oid) -> Option<RefUpdate> {
    let name = match name.parse::<RefName>() {
        Ok(name) => name,
        Err(e) => {
            tracing::warn!(%url, error = %e, "left out an update to a ref named invalidly");
            return None;
        }
    };
    let Some(change) = RefChange::from_oids(old, new) else {
        tracing::warn!(%url, %name, "left out an update naming no object on either side");
        return None;
    };
    Some(RefUpdate { name, change })
}
