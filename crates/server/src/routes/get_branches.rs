use crate::{
    ServerError, ServerResult,
    blocking::run_cancellable,
    routes::{login_only_for_https, proto_convert},
};

use common::RepoUrl;
use git_ops::Remote;
use proto::{GetBranchesRequest, GetBranchesResponse};

use axum_extra::protobuf::{Protobuf, ProtobufRejection};
use tracing::Instrument as _;

/// `POST /get-branches`: the branches the repository at the requested URL
/// has right now, read over SSH, HTTPS or from a local path as the URL's
/// form says. When the remote wants credentials the server can't supply,
/// the reply says so instead (`CredentialsNeeded`), with a success status:
/// it is an answer the client acts on, not a failure.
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
    let login = request.login.map(proto_convert::login);
    login_only_for_https(&url, login.as_ref())?;
    let span = tracing::info_span!("get_branches", %url);
    let outcome = run_cancellable(move |cancelled| {
        Remote::detached(&url)
            .login(login.as_ref())
            .cancelled_by(cancelled)
            .branches()
    })
    .instrument(span)
    .await?
    .map_err(ServerError::git)?;
    Ok(Protobuf(GetBranchesResponse {
        outcome: Some(proto_convert::get_branches_outcome(outcome)),
    }))
}
