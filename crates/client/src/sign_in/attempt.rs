use common::RepoUrl;
use proto::CredentialsNeeded;

/// What one request that may need a login came back with.
#[derive(Debug)]
pub(crate) enum Attempt<T> {
    /// The request did what it was for.
    Done(T),
    /// The remote at `url` wants credentials the server couldn't supply.
    CredentialsNeeded {
        /// The remote the server tried to sign in to.
        url: RepoUrl,
        /// Why it couldn't.
        needed: CredentialsNeeded,
    },
}
