use crate::{GitError, GitResult, InRepo, Remote, RemoteName, RepoPath, error::Git2Message};

use common::RepoUrl;

use std::{
    borrow::Cow,
    fmt::{Debug, Formatter, Result as FormatResult},
};

/// A local repository, opened.
pub struct Repo {
    repo: git2::Repository,
    path: RepoPath,
}

impl Repo {
    /// Opens the repository at `path`: its working folder, or a bare
    /// repository.
    ///
    /// # Errors
    ///
    /// [`GitError::OpenRepo`] when there is no repository there, or it
    /// can't be read.
    pub fn open(path: &RepoPath) -> GitResult<Self> {
        let repo = git2::Repository::open(path.as_path()).map_err(|e| {
            GitError::open_repo(format!(
                "failed to open the repository at {path}: {}",
                Git2Message(&e)
            ))
        })?;
        Ok(Self {
            repo,
            path: path.clone(),
        })
    }

    /// Where the repository is.
    #[must_use]
    pub fn path(&self) -> &RepoPath {
        &self.path
    }

    /// The remote this repository's config calls `name`, with the URL the
    /// config gives it.
    ///
    /// # Errors
    ///
    /// [`GitError::FindRemote`] when the repository has no such remote, or
    /// its URL isn't UTF-8. [`GitError::InvalidRemote`] when its URL isn't
    /// one this crate can reach.
    pub fn remote(&self, name: &RemoteName) -> GitResult<Remote<'_, InRepo<'_>>> {
        let remote = self.find_remote(name)?;
        let url: RepoUrl = remote
            .url()
            .map_err(|e| {
                GitError::find_remote(format!(
                    "remote {name} of the repository at {} has a URL that isn't UTF-8: {}",
                    self.path,
                    Git2Message(&e)
                ))
            })?
            .parse()
            .map_err(|e| {
                GitError::invalid_remote(format!(
                    "remote {name} of the repository at {}: {e}",
                    self.path
                ))
            })?;
        Ok(Remote::new(
            Cow::Owned(url),
            InRepo::new(self, name.clone()),
        ))
    }

    /// libgit2's handle on the remote called `name`.
    ///
    /// # Errors
    ///
    /// [`GitError::FindRemote`] when the repository has no such remote.
    pub(crate) fn find_remote(&self, name: &RemoteName) -> GitResult<git2::Remote<'_>> {
        self.repo.find_remote(name.as_str()).map_err(|e| {
            GitError::find_remote(format!(
                "the repository at {} has no remote {name}: {}",
                self.path,
                Git2Message(&e)
            ))
        })
    }
}

/// Shows where the repository is: libgit2's handle has no `Debug`.
impl Debug for Repo {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> FormatResult {
        formatter
            .debug_struct("Repo")
            .field("path", &self.path)
            .finish_non_exhaustive()
    }
}
