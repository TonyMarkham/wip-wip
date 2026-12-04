use crate::{
    Branch, BranchName, GitError, GitResult, Login, ObjectId, RemoteOutcome, error::Git2Message,
    remote::RemoteAccess,
};

use common::RepoUrl;

use git2::{Direction, Remote};
use std::sync::atomic::AtomicBool;

/// Asks the remote for its branches right now, like
/// `git ls-remote --heads <url>`. Needs no local repository.
///
/// The URL's transport decides how to sign in:
///
/// - SSH: the key comes from the SSH agent, and the host key must already
///   be in `~/.ssh/known_hosts`.
/// - HTTPS: a public repository needs nothing. For a private one the
///   credentials are `login` when given, otherwise what git's credential
///   helper saved. The certificate must be trusted by the system.
///
/// When the remote wants credentials that can't be supplied, the outcome
/// is [`RemoteOutcome::CredentialsNeeded`], not an error.
///
/// Blocks until the remote answers. Stops early once `cancelled` is set, but
/// only at libgit2's callbacks, which fire while connecting and signing in.
/// A credential helper that is waiting on the user holds the call until it
/// returns. Once the remote is sending its refs, the call runs to the end.
///
/// A branch whose name isn't valid by git's rules is left out and logged:
/// one bad ref from the remote doesn't hide the rest.
///
/// # Errors
///
/// - [`GitError::Cancelled`] when `cancelled` was set before the call or
///   while connecting.
/// - [`GitError::InvalidRemote`] when libgit2 refuses the URL.
/// - [`GitError::Connect`] when the remote can't be reached, or refuses the
///   connection for a reason other than missing credentials.
/// - [`GitError::ReadRefs`] when the remote's refs can't be read.
pub fn remote_branches(
    url: &RepoUrl,
    login: Option<&Login>,
    cancelled: &AtomicBool,
) -> GitResult<RemoteOutcome<Vec<Branch>>> {
    let access = RemoteAccess::new(url, login, cancelled);
    access.check_cancelled()?;
    let mut remote = Remote::create_detached(url.as_str()).map_err(|e| {
        GitError::invalid_remote(format!(
            "failed to set up remote {url}: {}",
            Git2Message(&e)
        ))
    })?;
    let connection = match remote.connect_auth(Direction::Fetch, Some(access.callbacks()), None) {
        Ok(connection) => connection,
        Err(e) => {
            if let Some(stopped) = access.stopped() {
                return stopped;
            }
            return Err(GitError::connect(format!(
                "failed to connect to {url}: {}",
                Git2Message(&e)
            )));
        }
    };
    let heads = connection.list().map_err(|e| {
        GitError::read_refs(format!(
            "failed to list the refs of {url}: {}",
            Git2Message(&e)
        ))
    })?;
    let mut branches = Vec::with_capacity(heads.len());
    for head in heads {
        match BranchName::from_ref_name(head.name()) {
            None => {}
            Some(Ok(name)) => branches.push(Branch {
                name,
                commit: ObjectId::from_oid(head.oid()),
            }),
            Some(Err(e)) => {
                tracing::warn!(%url, error = %e, "left out a branch the remote named invalidly");
            }
        }
    }
    Ok(RemoteOutcome::Done(branches))
}
