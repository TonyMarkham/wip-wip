use crate::{GitError, GitResult, error::Git2Message};

use std::{
    fmt::{Display, Formatter, Result as FormatResult},
    str::FromStr,
};

/// Branches are the refs under this prefix (see `git help gitglossary`).
const HEADS_PREFIX: &str = "refs/heads/";

/// A branch's name, such as `main` or `feature/server-client`, without
/// `refs/heads/`. Valid by git's rules for ref names
/// (`git help check-ref-format`), and never `HEAD` or starting with `-`.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct BranchName(String);

impl BranchName {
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

    /// The branch a full ref name such as `refs/heads/main` stands for.
    /// `None` when the ref isn't a branch (a tag, a remote-tracking ref,
    /// `HEAD`).
    ///
    /// # Errors
    ///
    /// [`GitError::InvalidBranchName`] when the ref is under `refs/heads/`
    /// but what follows isn't a valid branch name.
    pub(crate) fn from_ref_name(ref_name: &str) -> Option<GitResult<Self>> {
        ref_name.strip_prefix(HEADS_PREFIX).map(str::parse)
    }
}

impl Display for BranchName {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> FormatResult {
        formatter.write_str(&self.0)
    }
}

impl FromStr for BranchName {
    type Err = GitError;

    fn from_str(s: &str) -> GitResult<Self> {
        match git2::Branch::name_is_valid(s) {
            Ok(true) => Ok(Self(s.to_owned())),
            Ok(false) => Err(GitError::invalid_branch_name(format!(
                "{s} is not a valid branch name (see `git help check-ref-format`)"
            ))),
            Err(e) => Err(GitError::invalid_branch_name(format!(
                "{s} could not be checked as a branch name: {}",
                Git2Message(&e)
            ))),
        }
    }
}
