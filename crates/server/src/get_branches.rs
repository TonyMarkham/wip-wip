use crate::{
    ServerError, ServerResult, cancel_on_drop::CancelOnDrop, remote_branches::remote_branches,
};

use common::RepoUrl;
use proto::{GetBranchesRequest, GetBranchesResponse};

use axum_extra::protobuf::{Protobuf, ProtobufRejection};
use std::sync::atomic::Ordering;

/// `POST /get-branches`: the branches the repository at the requested URL
/// has right now, read over SSH or HTTPS as the URL's form says.
///
/// The request is taken as a `Result` so that a body that isn't a
/// `GetBranchesRequest` also gets an `ErrorResponse`, not axum's plain-text
/// rejection.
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
    // Dropped with this handler's future if the client goes away, which
    // tells the git work to stop at its next callback.
    let cancel = CancelOnDrop::new();
    let cancelled = cancel.flag();
    // git2 blocks until the remote answers, so it runs off the async threads.
    let branches = tokio::task::spawn_blocking(move || {
        let branches = remote_branches(&url, &cancelled);
        if cancelled.load(Ordering::Relaxed) {
            tracing::info!(%url, "the client went away before the git work finished, so its result is dropped");
        }
        branches
    })
    .await
        .map_err(|e| ServerError::task(format!("the git task stopped before finishing: {e}")))??;
    Ok(Protobuf(GetBranchesResponse { branches }))
}
