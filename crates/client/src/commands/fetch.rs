use crate::{
    ClientError, ClientResult,
    server_connection::ServerConnection,
    sign_in::{Attempt, with_logins},
};

use common::RepoUrl;
use proto::{FetchOutcome, FetchSummary};

use std::path::Path;

/// Fetches the remote called `remote` into the repository at `repo_path`,
/// and returns what changed. The path is made absolute here, because the
/// server's working folder isn't this one. When an HTTPS remote needs a
/// login the server can't supply, asks you on the terminal and sends the
/// request again (see [`with_logins`]).
///
/// # Errors
///
/// [`ClientError::Request`] when the path can't be made absolute or isn't
/// UTF-8. What [`with_logins`] returns, and [`ClientError::Decode`] when a
/// reply has no outcome or names a remote URL that isn't one.
pub(crate) async fn fetch(
    server: &mut ServerConnection,
    repo_path: &Path,
    remote: &str,
) -> ClientResult<FetchSummary> {
    let absolute = std::path::absolute(repo_path).map_err(|e| {
        ClientError::request(format!(
            "failed to make {} absolute: {e}",
            repo_path.display()
        ))
    })?;
    let repo_path = absolute.to_str().ok_or_else(|| {
        ClientError::request(format!(
            "{} isn't UTF-8, which the server's protocol needs",
            absolute.display()
        ))
    })?;
    with_logins(async |login| {
        let response = server.fetch(repo_path, remote, login).await?;
        let outcome = response
            .outcome
            .ok_or_else(|| ClientError::decode("the server's fetch reply has no outcome"))?;
        match outcome {
            FetchOutcome::Summary(summary) => Ok(Attempt::Done(summary)),
            FetchOutcome::CredentialsNeeded(needed) => {
                let url: RepoUrl = response.remote_url.parse().map_err(|e| {
                    ClientError::decode(format!(
                        "the server's fetch reply names a remote URL that isn't one: {e}"
                    ))
                })?;
                Ok(Attempt::CredentialsNeeded { url, needed })
            }
        }
    })
    .await
}
