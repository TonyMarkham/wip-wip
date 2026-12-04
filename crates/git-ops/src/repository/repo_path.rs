use crate::{GitError, GitResult};

use std::{
    fmt::{Display, Formatter, Result as FormatResult},
    path::{Path, PathBuf},
    str::FromStr,
};

/// Where a local repository is: an absolute path, to its working folder or
/// to a bare repository.
///
/// Absolute only, because the process that opens it may not share the
/// working folder of the one that named it: the server's isn't the
/// client's.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct RepoPath(PathBuf);

impl RepoPath {
    /// The path.
    #[must_use]
    pub fn as_path(&self) -> &Path {
        &self.0
    }
}

impl Display for RepoPath {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> FormatResult {
        self.0.display().fmt(formatter)
    }
}

impl FromStr for RepoPath {
    type Err = GitError;

    fn from_str(s: &str) -> GitResult<Self> {
        let path = PathBuf::from(s);
        if path.is_absolute() {
            Ok(Self(path))
        } else {
            Err(GitError::invalid_repo_path(format!(
                "{s} is not an absolute path to a repository"
            )))
        }
    }
}
