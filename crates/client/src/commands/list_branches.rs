use crate::{
    ClientError, ClientResult,
    server_connection::ServerConnection,
    sign_in::{Attempt, with_logins},
};

use common::RepoUrl;
use proto::{Branch, GetBranchesOutcome};

/// The branches the repository at `url` has right now. When an HTTPS remote
/// needs a login the server can't supply, asks you on the terminal and sends
/// the request again (see [`with_logins`]).
///
/// # Errors
///
/// What [`with_logins`] returns, and [`ClientError::Decode`] when a reply
/// has no outcome.
pub(crate) async fn list_branches(
    server: &mut ServerConnection,
    url: &RepoUrl,
) -> ClientResult<Vec<Branch>> {
    with_logins(async |login| {
        let outcome = server
            .get_branches(url, login)
            .await?
            .outcome
            .ok_or_else(|| ClientError::decode("the server's get-branches reply has no outcome"))?;
        Ok(match outcome {
            GetBranchesOutcome::Branches(branches) => Attempt::Done(branches.branches),
            GetBranchesOutcome::CredentialsNeeded(needed) => Attempt::CredentialsNeeded {
                url: url.clone(),
                needed,
            },
        })
    })
    .await
}
