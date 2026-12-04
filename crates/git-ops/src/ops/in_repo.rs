use crate::{RemoteName, Repo};

/// Where a [`Remote`](crate::Remote) from a local repository's config comes
/// from: that repository, and the name it gives the remote. Such a remote
/// can be fetched into the repository.
#[derive(Debug)]
pub struct InRepo<'a> {
    repo: &'a Repo,
    name: RemoteName,
}

impl<'a> InRepo<'a> {
    #[must_use]
    pub(crate) fn new(repo: &'a Repo, name: RemoteName) -> Self {
        Self { repo, name }
    }

    /// The repository whose config names the remote.
    #[must_use]
    pub(crate) fn repo(&self) -> &'a Repo {
        self.repo
    }

    /// The name the repository gives the remote.
    #[must_use]
    pub(crate) fn name(&self) -> &RemoteName {
        &self.name
    }
}
