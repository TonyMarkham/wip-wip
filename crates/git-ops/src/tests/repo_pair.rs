use crate::{GitError, RemoteName, RepoPath};

use common::RepoUrl;

use git2::{Oid, Repository, RepositoryInitOptions, Signature};
use std::{error::Error, path::PathBuf};
use tempfile::TempDir;

/// The branch both repositories start on.
pub(crate) const MAIN: &str = "main";
/// The name `local` gives `upstream`.
pub(crate) const ORIGIN: &str = "origin";
/// Where a fetch from `origin` puts `upstream`'s `main`.
pub(crate) const ORIGIN_MAIN: &str = "refs/remotes/origin/main";
const UPSTREAM_FOLDER: &str = "upstream";
const LOCAL_FOLDER: &str = "local";
const AUTHOR_NAME: &str = "wip-wip tests";
const AUTHOR_EMAIL: &str = "tests@wip-wip.invalid";

/// Two repositories in a temporary folder, removed when this is dropped:
/// `upstream`, which tests commit to, and `local`, whose remote `origin` is
/// `upstream`'s path. A local remote needs no network and no sign-in.
pub(crate) struct RepoPair {
    upstream: Repository,
    upstream_path: PathBuf,
    local_path: PathBuf,
    /// Last, so the repositories are closed before the folder goes.
    _folder: TempDir,
}

impl RepoPair {
    pub(crate) fn new() -> Result<Self, Box<dyn Error>> {
        let folder = TempDir::new()?;
        let mut options = RepositoryInitOptions::new();
        options.initial_head(MAIN);
        let upstream_path = folder.path().join(UPSTREAM_FOLDER);
        let upstream = Repository::init_opts(&upstream_path, &options)?;
        let local_path = folder.path().join(LOCAL_FOLDER);
        let local = Repository::init_opts(&local_path, &options)?;
        let upstream_text = upstream_path
            .to_str()
            .ok_or("the temporary folder's path isn't UTF-8")?;
        local.remote(ORIGIN, upstream_text)?;
        Ok(Self {
            upstream,
            upstream_path,
            local_path,
            _folder: folder,
        })
    }

    /// Adds an empty commit to `upstream`'s `main`, and returns its ID.
    pub(crate) fn commit_upstream(&self, message: &str) -> Result<Oid, git2::Error> {
        let signature = Signature::now(AUTHOR_NAME, AUTHOR_EMAIL)?;
        let tree_id = self.upstream.index()?.write_tree()?;
        let tree = self.upstream.find_tree(tree_id)?;
        // None while `main` has no commit yet.
        let parent = self
            .upstream
            .head()
            .ok()
            .map(|head| head.peel_to_commit())
            .transpose()?;
        let parents: Vec<&git2::Commit<'_>> = parent.iter().collect();
        self.upstream.commit(
            Some("HEAD"),
            &signature,
            &signature,
            message,
            &tree,
            &parents,
        )
    }

    /// Where `local` is.
    pub(crate) fn local_path(&self) -> Result<RepoPath, Box<dyn Error>> {
        let text = self
            .local_path
            .to_str()
            .ok_or("the temporary folder's path isn't UTF-8")?;
        Ok(text.parse()?)
    }

    /// `upstream`'s path, as a URL.
    pub(crate) fn upstream_url(&self) -> Result<RepoUrl, Box<dyn Error>> {
        let text = self
            .upstream_path
            .to_str()
            .ok_or("the temporary folder's path isn't UTF-8")?;
        Ok(text.parse()?)
    }

    /// The name `local` gives `upstream`.
    pub(crate) fn origin() -> Result<RemoteName, GitError> {
        ORIGIN.parse()
    }
}
