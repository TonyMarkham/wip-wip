use crate::{
    ServerError, ServerResult, cancel_on_drop::CancelOnDrop, remote_branches::remote_branches,
};

use common::{RepoUrl, Transport};
use proto::{GetBranchesRequest, GetBranchesResponse};

use axum_extra::protobuf::{Protobuf, ProtobufRejection};
use std::sync::atomic::Ordering;

/// `POST /get-branches`: the branches the repository at the requested URL
/// has right now, read over SSH or HTTPS as the URL's form says. When the
/// remote wants credentials the server can't supply, the reply says so
/// instead (`CredentialsNeeded`), with a success status: it is an answer
/// the client acts on, not a failure.
///
/// The request is taken as a `Result` so that a body that isn't a
/// `GetBranchesRequest` also gets an `ErrorResponse`, not axum's plain-text
/// rejection. The request is never logged: it may carry a password.
pub(crate) async fn get_branches(
    request: std::result::Result<Protobuf<GetBranchesRequest>, ProtobufRejection>,
) -> ServerResult<Protobuf<GetBranchesResponse>> {
    let Protobuf(request) = request.map_err(|e| {
        ServerError::invalid_request(format!("failed to decode the get-branches request: {e}"))
    })?;
    let url: RepoUrl = request
        .url
        .parse()
        .map_err(|e| ServerError::invalid_request(format!("{e}")))?;
    let login = request.login;
    match url.transport() {
        Transport::Https => {}
        Transport::Ssh if login.is_none() => {}
        Transport::Ssh => {
            return Err(ServerError::invalid_request(format!(
                "a login was sent for {url}, but logins are only for HTTPS URLs: SSH signs in with the SSH agent"
            )));
        }
    }
    // Dropped with this handler's future if the client goes away, which
    // tells the git work to stop at its next callback.
    let cancel = CancelOnDrop::new();
    let cancelled = cancel.flag();
    // git2 blocks until the remote answers, so it runs off the async threads.
    let outcome = tokio::task::spawn_blocking(move || {
        let outcome = remote_branches(&url, login.as_ref(), &cancelled);
        if cancelled.load(Ordering::Relaxed) {
            tracing::info!(%url, "the client went away before the git work finished, so its result is dropped");
        }
        outcome
    })
    .await
        .map_err(|e| ServerError::task(format!("the git task stopped before finishing: {e}")))??;
    Ok(Protobuf(GetBranchesResponse {
        outcome: Some(outcome),
    }))
}
