use crate::{ServerError, ServerResult, cancel_on_drop::CANCELLED_MESSAGE, sign_in::SignIn};

use common::RepoUrl;
use proto::{Branch, Branches, GetBranchesOutcome, Login};

use git2::{CertificateCheckStatus, Direction, Remote, RemoteCallbacks};
use std::sync::atomic::{AtomicBool, Ordering};

/// Branches are the refs under this prefix (see `git help gitglossary`).
const HEADS_PREFIX: &str = "refs/heads/";

/// Asks the remote for its branches right now, like
/// `git ls-remote --heads <url>`. Needs no local repository.
///
/// The URL's transport decides how to sign in (see [`SignIn`]):
///
/// - SSH: the key comes from your SSH agent, and the host key must already
///   be in `~/.ssh/known_hosts`.
/// - HTTPS: a public repository needs nothing. For a private one the
///   credentials are `login` when given, otherwise what git's credential
///   helper saved. The certificate must be trusted by the system.
///
/// When the remote wants credentials the server can't supply, the outcome
/// is `CredentialsNeeded`, not an error.
///
/// Blocks until the remote answers. Stops early once `cancelled` is set, but
/// only at libgit2's callbacks, which fire while connecting and signing in.
/// A credential helper that is waiting on you holds the call until it
/// returns. Once the remote is sending its refs, the call runs to the end.
pub(crate) fn remote_branches(
    url: &RepoUrl,
    login: Option<&Login>,
    cancelled: &AtomicBool,
) -> ServerResult<GetBranchesOutcome> {
    let mut remote = Remote::create_detached(url.as_str()).map_err(|e| {
        ServerError::git(format!("failed to set up remote {url}: {}", describe(&e)))
    })?;

    let sign_in = SignIn::new(url.transport(), login, cancelled);
    let mut callbacks = RemoteCallbacks::new();
    callbacks.credentials(|callback_url, username, allowed| {
        sign_in.answer(callback_url, username, allowed)
    });

    // Passthrough leaves the check to libgit2: over SSH it compares the host
    // key against ~/.ssh/known_hosts, over HTTPS it validates the TLS
    // certificate against the system's trusted roots. Either way it refuses
    // a host it can't verify.
    callbacks.certificate_check(|_cert, _host| {
        if cancelled.load(Ordering::Relaxed) {
            return Err(git2::Error::from_str(CANCELLED_MESSAGE));
        }
        Ok(CertificateCheckStatus::CertificatePassthrough)
    });

    let connection = match remote.connect_auth(Direction::Fetch, Some(callbacks), None) {
        Ok(connection) => connection,
        Err(e) => {
            return match sign_in.needed() {
                Some(needed) => Ok(GetBranchesOutcome::CredentialsNeeded(needed)),
                None => Err(ServerError::git(format!(
                    "failed to connect to {url}: {}",
                    describe(&e)
                ))),
            };
        }
    };
    let heads = connection.list().map_err(|e| {
        ServerError::git(format!(
            "failed to list the refs of {url}: {}",
            describe(&e)
        ))
    })?;
    let branches = heads
        .iter()
        .filter_map(|head| {
            head.name().strip_prefix(HEADS_PREFIX).map(|name| Branch {
                name: name.to_owned(),
                commit: head.oid().to_string(),
            })
        })
        .collect();
    Ok(GetBranchesOutcome::Branches(Branches { branches }))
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
