use crate::{CommonError, CommonResult, Transport};

use std::{
    fmt::{Display, Formatter, Result as FormatResult},
    str::FromStr,
};

/// Starts the URL form of an SSH address (`ssh://user@host/path`).
const SSH_SCHEME: &str = "ssh://";
/// Starts an HTTPS address (`https://host/path`).
const HTTPS_SCHEME: &str = "https://";
/// Ends every URL scheme. An address with any scheme not named above is
/// refused, plain `http://` included: a credential helper would send the
/// password over it in the clear.
const SCHEME_SEPARATOR: &str = "://";
/// Separates the user from the host.
const USER_SEPARATOR: char = '@';
/// Separates user and password in a URL's `user:password@` part.
const PASSWORD_SEPARATOR: char = ':';
/// Separates host and path in the scp-like form (`user@host:path`).
const SCP_PATH_SEPARATOR: char = ':';
/// Separates host and path in the URL forms.
const URL_PATH_SEPARATOR: char = '/';

/// The address of a git repository, validated when parsed. The form it
/// was given in decides the [`Transport`].
///
/// Three forms are accepted, as git accepts them:
///
/// - scp-like SSH: `git@github.com:TonyMarkham/wip-wip.git`
/// - SSH URL: `ssh://git@github.com/TonyMarkham/wip-wip.git`
/// - HTTPS URL: `https://github.com/TonyMarkham/wip-wip.git`
///
/// The SSH forms must name a user: the SSH agent's key signs in as that
/// user. The HTTPS form may name a user but never a password, because the
/// address is logged and echoed in errors.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RepoUrl {
    url: String,
    transport: Transport,
}

impl RepoUrl {
    /// The address as it was given.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.url
    }

    /// How the server reaches this repository.
    #[must_use]
    pub fn transport(&self) -> Transport {
        self.transport
    }
}

impl FromStr for RepoUrl {
    type Err = CommonError;

    fn from_str(s: &str) -> CommonResult<Self> {
        if let Some(rest) = s.strip_prefix(HTTPS_SCHEME)
            && has_password(rest)
        {
            // The address is left out of the message: it holds the password.
            return Err(CommonError::invalid_repo_url(
                "the HTTPS repository URL carries a password; leave it out and let git's credential helper supply it",
            ));
        }
        let transport = if s.chars().any(char::is_whitespace) {
            None
        } else if let Some(rest) = s.strip_prefix(SSH_SCHEME) {
            is_ssh_url(rest).then_some(Transport::Ssh)
        } else if let Some(rest) = s.strip_prefix(HTTPS_SCHEME) {
            is_https_url(rest).then_some(Transport::Https)
        } else if s.contains(SCHEME_SEPARATOR) {
            None
        } else {
            is_scp_like(s).then_some(Transport::Ssh)
        };
        let Some(transport) = transport else {
            return Err(CommonError::invalid_repo_url(format!(
                "{s} is not a repository URL (expected user@host:path, ssh://user@host/path or https://host/path)"
            )));
        };
        Ok(Self {
            url: s.to_owned(),
            transport,
        })
    }
}

impl Display for RepoUrl {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> FormatResult {
        formatter.write_str(&self.url)
    }
}

/// True for `user@host/path`, what follows `ssh://`.
fn is_ssh_url(rest: &str) -> bool {
    rest.split_once(URL_PATH_SEPARATOR)
        .is_some_and(|(authority, path)| has_user_and_host(authority) && !path.is_empty())
}

/// True for `[user@]host[:port]/path`, what follows `https://`.
fn is_https_url(rest: &str) -> bool {
    rest.split_once(URL_PATH_SEPARATOR)
        .is_some_and(|(authority, path)| {
            let has_host = if authority.contains(USER_SEPARATOR) {
                has_user_and_host(authority)
            } else {
                !authority.is_empty()
            };
            has_host && !path.is_empty()
        })
}

/// True for `user@host:path`, with no `/` before the `:` (git reads an
/// address with one as a local path).
fn is_scp_like(s: &str) -> bool {
    s.split_once(SCP_PATH_SEPARATOR)
        .is_some_and(|(user_host, path)| {
            !user_host.contains(URL_PATH_SEPARATOR)
                && has_user_and_host(user_host)
                && !path.is_empty()
        })
}

/// True when what follows a URL's scheme starts with `user:password@`.
fn has_password(rest: &str) -> bool {
    let authority = rest
        .split_once(URL_PATH_SEPARATOR)
        .map_or(rest, |(authority, _path)| authority);
    authority
        .split_once(USER_SEPARATOR)
        .is_some_and(|(user_info, _host)| user_info.contains(PASSWORD_SEPARATOR))
}

/// True for `user@host`, with neither part empty and only one `@`.
fn has_user_and_host(user_host: &str) -> bool {
    user_host
        .split_once(USER_SEPARATOR)
        .is_some_and(|(user, host)| {
            !user.is_empty() && !host.is_empty() && !host.contains(USER_SEPARATOR)
        })
}
