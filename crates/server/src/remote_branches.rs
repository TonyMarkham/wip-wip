use crate::{ServerError, ServerResult};

use common::RepoUrl;
use proto::Branch;

use git2::{CertificateCheckStatus, Cred, CredentialType, Direction, Remote, RemoteCallbacks};
use std::{
    cell::Cell,
    sync::atomic::{AtomicBool, Ordering},
};

/// Branches are the refs under this prefix (see `git help gitglossary`).
const HEADS_PREFIX: &str = "refs/heads/";

/// What a callback tells libgit2 when it aborts because the request is gone.
const CANCELLED: &str = "the request was cancelled because its client went away";

/// Asks the remote for its branches right now, over SSH, like
/// `git ls-remote --heads <url>`. Needs no local repository.
///
/// The key comes from your SSH agent, and the host key must already be in
/// `~/.ssh/known_hosts`. Blocks until the remote answers.
///
/// Stops early once `cancelled` is set, but only at libgit2's callbacks,
/// which fire while connecting and signing in. Once the remote is sending
/// its refs, the call runs to the end.
pub(crate) fn remote_branches(url: &RepoUrl, cancelled: &AtomicBool) -> ServerResult<Vec<Branch>> {
    let mut remote = Remote::create_detached(url.as_str()).map_err(|e| {
        ServerError::git(format!("failed to set up remote {url}: {}", describe(&e)))
    })?;

    // libgit2 calls the credentials callback again each time a key is
    // refused. Without this flag it would ask the agent forever.
    let asked_agent = Cell::new(false);
    let mut callbacks = RemoteCallbacks::new();
    callbacks.credentials(|_url, username, allowed| {
        if cancelled.load(Ordering::Relaxed) {
            return Err(git2::Error::from_str(CANCELLED));
        }
        if !allowed.contains(CredentialType::SSH_KEY) {
            return Err(git2::Error::from_str(
                "the remote asked for credentials other than an SSH key",
            ));
        }
        if asked_agent.replace(true) {
            return Err(git2::Error::from_str(
                "the remote refused every key the SSH agent offered",
            ));
        }
        let username =
            username.ok_or_else(|| git2::Error::from_str("the URL names no user to sign in as"))?;
        Cred::ssh_key_from_agent(username)
    });

    // Passthrough leaves the host key check to libgit2, which compares it
    // against ~/.ssh/known_hosts and refuses unknown hosts.
    callbacks.certificate_check(|_cert, _host| {
        if cancelled.load(Ordering::Relaxed) {
            return Err(git2::Error::from_str(CANCELLED));
        }
        Ok(CertificateCheckStatus::CertificatePassthrough)
    });

    let connection = remote
        .connect_auth(Direction::Fetch, Some(callbacks), None)
        .map_err(|e| ServerError::git(format!("failed to connect to {url}: {}", describe(&e))))?;
    let heads = connection.list().map_err(|e| {
        ServerError::git(format!(
            "failed to list the refs of {url}: {}",
            describe(&e)
        ))
    })?;
    Ok(heads
        .iter()
        .filter_map(|head| {
            head.name().strip_prefix(HEADS_PREFIX).map(|name| Branch {
                name: name.to_owned(),
                commit: head.oid().to_string(),
            })
        })
        .collect())
}

/// git2's own `Display` keeps the trailing newline of the message the remote
/// sent, which breaks the error onto two lines. This keeps it on one.
fn describe(e: &git2::Error) -> String {
    format!(
        "{} (class {:?}, code {:?})",
        e.message().trim_end(),
        e.class(),
        e.code()
    )
}
