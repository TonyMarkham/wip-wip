use crate::{CommonError, CommonResult};

use std::{
    fmt::{Display, Formatter, Result as FormatResult},
    str::FromStr,
};

/// Starts the URL form of an SSH address (`ssh://user@host/path`).
const SSH_SCHEME: &str = "ssh://";
/// Ends every URL scheme. An address with any other scheme isn't SSH.
const SCHEME_SEPARATOR: &str = "://";
/// Separates the user from the host.
const USER_SEPARATOR: char = '@';
/// Separates host and path in the scp-like form (`user@host:path`).
const SCP_PATH_SEPARATOR: char = ':';
/// Separates host and path in the URL form.
const URL_PATH_SEPARATOR: char = '/';

/// The SSH address of a git repository, validated when parsed.
///
/// Two forms are accepted, as git accepts them:
///
/// - scp-like: `git@github.com:TonyMarkham/wip-wip.git`
/// - URL: `ssh://git@github.com/TonyMarkham/wip-wip.git`
///
/// Both must name a user: the SSH agent's key signs in as that user.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RepoUrl(String);

impl RepoUrl {
    /// The address as it was given.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl FromStr for RepoUrl {
    type Err = CommonError;

    fn from_str(s: &str) -> CommonResult<Self> {
        let valid = !s.chars().any(char::is_whitespace)
            && match s.strip_prefix(SSH_SCHEME) {
                Some(rest) => {
                    rest.split_once(URL_PATH_SEPARATOR)
                        .is_some_and(|(authority, path)| {
                            has_user_and_host(authority) && !path.is_empty()
                        })
                }
                None => {
                    !s.contains(SCHEME_SEPARATOR)
                        && s.split_once(SCP_PATH_SEPARATOR)
                            .is_some_and(|(user_host, path)| {
                                !user_host.contains(URL_PATH_SEPARATOR)
                                    && has_user_and_host(user_host)
                                    && !path.is_empty()
                            })
                }
            };
        if valid {
            Ok(Self(s.to_owned()))
        } else {
            Err(CommonError::invalid_repo_url(format!(
                "{s} is not an SSH repository URL (expected user@host:path or ssh://user@host/path)"
            )))
        }
    }
}

impl Display for RepoUrl {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> FormatResult {
        formatter.write_str(&self.0)
    }
}

/// True for `user@host`, with neither part empty and only one `@`.
fn has_user_and_host(user_host: &str) -> bool {
    user_host
        .split_once(USER_SEPARATOR)
        .is_some_and(|(user, host)| {
            !user.is_empty() && !host.is_empty() && !host.contains(USER_SEPARATOR)
        })
}
