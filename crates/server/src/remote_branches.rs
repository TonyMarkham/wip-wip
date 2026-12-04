use crate::{ServerError, ServerResult};

use common::{RepoUrl, Transport};
use proto::Branch;

use git2::{
    CertificateCheckStatus, Config, Cred, CredentialType, Direction, Remote, RemoteCallbacks,
};
use std::{
    cell::Cell,
    sync::atomic::{AtomicBool, Ordering},
};

/// Branches are the refs under this prefix (see `git help gitglossary`).
const HEADS_PREFIX: &str = "refs/heads/";

/// What a callback tells libgit2 when it aborts because the request is gone.
const CANCELLED: &str = "the request was cancelled because its client went away";

/// Asks the remote for its branches right now, like
/// `git ls-remote --heads <url>`. Needs no local repository.
///
/// The URL's [`Transport`] decides how to sign in:
///
/// - SSH: the key comes from your SSH agent, and the host key must already
///   be in `~/.ssh/known_hosts`.
/// - HTTPS: a public repository needs nothing. For a private one the
///   credentials come from git's credential helper (`credential.helper` in
///   your git config), and the certificate must be trusted by the system.
///
/// Blocks until the remote answers. Stops early once `cancelled` is set, but
/// only at libgit2's callbacks, which fire while connecting and signing in.
/// A credential helper that is waiting on you holds the call until it
/// returns. Once the remote is sending its refs, the call runs to the end.
pub(crate) fn remote_branches(url: &RepoUrl, cancelled: &AtomicBool) -> ServerResult<Vec<Branch>> {
    let mut remote = Remote::create_detached(url.as_str()).map_err(|e| {
        ServerError::git(format!("failed to set up remote {url}: {}", describe(&e)))
    })?;

    // libgit2 calls the credentials callback again each time the remote
    // refuses what it got. Without this flag it would retry forever.
    let asked = Cell::new(false);
    let mut callbacks = RemoteCallbacks::new();
    callbacks.credentials(|callback_url, username, allowed| {
        if cancelled.load(Ordering::Relaxed) {
            return Err(git2::Error::from_str(CANCELLED));
        }
        if asked.replace(true) {
            return Err(git2::Error::from_str(match url.transport() {
                Transport::Ssh => "the remote refused every key the SSH agent offered",
                Transport::Https => {
                    "the remote refused the credentials git's credential helper supplied"
                }
            }));
        }
        match url.transport() {
            Transport::Ssh => ssh_credentials(username, allowed),
            Transport::Https => https_credentials(callback_url, username, allowed),
        }
    });

    // Passthrough leaves the check to libgit2: over SSH it compares the host
    // key against ~/.ssh/known_hosts, over HTTPS it validates the TLS
    // certificate against the system's trusted roots. Either way it refuses
    // a host it can't verify.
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

/// Signs in with the SSH agent's key, as the user the URL names.
fn ssh_credentials(username: Option<&str>, allowed: CredentialType) -> Result<Cred, git2::Error> {
    if !allowed.contains(CredentialType::SSH_KEY) {
        return Err(git2::Error::from_str(
            "the remote asked for credentials other than an SSH key",
        ));
    }
    let username =
        username.ok_or_else(|| git2::Error::from_str("the URL names no user to sign in as"))?;
    Cred::ssh_key_from_agent(username)
}

/// Signs in with what git's credential helper holds for this URL, such as
/// Git Credential Manager on Windows. libgit2 only asks after the remote
/// answers 401, so a public repository never gets here.
fn https_credentials(
    url: &str,
    username: Option<&str>,
    allowed: CredentialType,
) -> Result<Cred, git2::Error> {
    if !allowed.contains(CredentialType::USER_PASS_PLAINTEXT) {
        return Err(git2::Error::from_str(
            "the remote asked for credentials other than a user name and password",
        ));
    }
    // The system, global and XDG git config: where credential.helper is set.
    let config = Config::open_default()?;
    Cred::credential_helper(&config, url, username)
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
