use crate::{GitError, GitResult};

use std::{
    fmt::{Display, Formatter, Result as FormatResult},
    str::FromStr,
};

/// A full ref name, such as `refs/heads/main`, `refs/remotes/origin/main`
/// or `refs/tags/v1.0`. Valid by git's rules for ref names
/// (`git help check-ref-format`).
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct RefName(String);

impl RefName {
    /// The name as text.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }

    /// The name as text, without copying it.
    #[must_use]
    pub fn into_string(self) -> String {
        self.0
    }
}

impl Display for RefName {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> FormatResult {
        formatter.write_str(&self.0)
    }
}

impl FromStr for RefName {
    type Err = GitError;

    fn from_str(s: &str) -> GitResult<Self> {
        if git2::Reference::is_valid_name(s) {
            Ok(Self(s.to_owned()))
        } else {
            Err(GitError::invalid_ref_name(format!(
                "{s} is not a valid ref name (see `git help check-ref-format`)"
            )))
        }
    }
}
