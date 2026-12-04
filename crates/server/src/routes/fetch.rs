use crate::{
    ServerError, ServerResult,
    blocking::run_cancellable,
    routes::{login_only_for_https, proto_convert},
};

use common::RepoUrl;
use git_ops::{FetchSummary, Login, RemoteName, RemoteOutcome, Repo, RepoPath};
use proto::{FetchRequest, FetchResponse};

use axum_extra::protobuf::{Protobuf, ProtobufRejection};
use std::sync::atomic::AtomicBool;
use tracing::Instrument as _;

/// `POST /fetch`: fetches the named remote into the local repository at the
/// requested path, with the URL and refspecs the repository's config gives
/// that remote. The reply names the URL it fetched from. When the remote
/// wants credentials the server can't supply, the reply says so instead
/// (`CredentialsNeeded`), with a success status, as `POST /get-branches`
/// does.
///
/// The request is never logged: it may carry a password.
pub(crate) async fn fetch(
    request: std::result::Result<Protobuf<FetchRequest>, ProtobufRejection>,
) -> ServerResult<Protobuf<FetchResponse>> {
    let Protobuf(request) = request.map_err(|e| {
        ServerError::invalid_request(format!("failed to decode the fetch request: {e}"))
    })?;
    let path: RepoPath = request.repo_path.parse().map_err(ServerError::git)?;
    let remote: RemoteName = request.remote.parse().map_err(ServerError::git)?;
    let login = request.login.map(proto_convert::login);
    let span = tracing::info_span!("fetch", %path, %remote);
    let (url, outcome) =
        run_cancellable(move |cancelled| fetch_into(&path, &remote, login.as_ref(), cancelled))
            .instrument(span)
            .await??;
    Ok(Protobuf(FetchResponse {
        remote_url: url.to_string(),
        outcome: Some(proto_convert::fetch_outcome(outcome)),
    }))
}

/// Opens the repository at `path`, checks `login` suits its remote `name`,
/// and fetches. Blocks. Returns the remote's URL with the outcome.
fn fetch_into(
    path: &RepoPath,
    name: &RemoteName,
    login: Option<&Login>,
    cancelled: &AtomicBool,
) -> ServerResult<(RepoUrl, RemoteOutcome<FetchSummary>)> {
    let repo = Repo::open(path).map_err(ServerError::git)?;
    let remote = repo.remote(name).map_err(ServerError::git)?;
    let url = remote.url().clone();
    login_only_for_https(&url, login)?;
    let outcome = remote
        .login(login)
        .cancelled_by(cancelled)
        .fetch()
        .map_err(ServerError::git)?;
    Ok((url, outcome))
}
