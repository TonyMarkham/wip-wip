use crate::{GitError, GitResult};

use std::{
    fmt::{Display, Formatter, Result as FormatResult},
    str::FromStr,
};

/// The name a repository gives one of its remotes, such as `origin`. Valid
/// by git's rules for remote names.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct RemoteName(String);

impl RemoteName {
    /// The name as text.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl Display for RemoteName {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> FormatResult {
        formatter.write_str(&self.0)
    }
}

impl FromStr for RemoteName {
    type Err = GitError;

    fn from_str(s: &str) -> GitResult<Self> {
        if git2::Remote::is_valid_name(s) {
            Ok(Self(s.to_owned()))
        } else {
            Err(GitError::invalid_remote_name(format!(
                "{s} is not a valid remote name"
            )))
        }
    }
}
