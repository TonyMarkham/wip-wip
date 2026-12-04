use crate::{ServerError, ServerResult};

use common::{RepoUrl, Transport};
use git_ops::Login;

/// Refuses a login sent for a remote that never takes one: SSH signs in
/// with the SSH agent, and a local repository needs nothing.
///
/// # Errors
///
/// [`ServerError::InvalidRequest`] when `login` is given for a URL that
/// isn't HTTPS.
#[track_caller]
pub(crate) fn login_only_for_https(url: &RepoUrl, login: Option<&Login>) -> ServerResult<()> {
    match (url.transport(), login) {
        (Transport::Https, _) | (Transport::Ssh | Transport::Local, None) => Ok(()),
        (Transport::Ssh | Transport::Local, Some(_)) => Err(ServerError::invalid_request(format!(
            "a login was sent for {url}, but logins are only for HTTPS URLs: SSH signs in with the SSH agent, and a local repository needs none"
        ))),
    }
}
