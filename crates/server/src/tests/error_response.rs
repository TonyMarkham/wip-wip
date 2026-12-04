use crate::ServerError;

use common::RepoUrl;
use git_ops::remote_branches;
use proto::ErrorResponse;

use axum::{http::StatusCode, response::IntoResponse as _};
use http_body_util::BodyExt as _;
use prost::Message as _;
use std::sync::atomic::AtomicBool;

const MESSAGE: &str = "git@example.com is not an SSH repository URL";
/// Port 0 on the loopback address: the connection is refused at once,
/// without touching the network.
const UNREACHABLE_URL: &str = "ssh://git@127.0.0.1:0/wip-wip.git";

#[tokio::test]
async fn given_an_invalid_request_error_when_it_becomes_a_response_then_the_client_gets_400_with_message_and_location()
-> Result<(), Box<dyn std::error::Error>> {
    // given
    let error = ServerError::invalid_request(MESSAGE);
    let raised_on = line!() - 1;

    // when
    let response = error.into_response();

    // then
    assert_eq!(response.status(), StatusCode::BAD_REQUEST);
    let body = response.into_body().collect().await?.to_bytes();
    let decoded = ErrorResponse::decode(body)?;
    assert_eq!(decoded.message, MESSAGE);
    let location = decoded
        .location
        .ok_or("the error response has no location")?;
    assert!(location.file.ends_with("error_response.rs"));
    assert_eq!(location.line, raised_on);
    Ok(())
}

#[tokio::test]
async fn given_a_git_connect_error_when_it_becomes_a_response_then_the_client_gets_502_with_where_git_ops_raised_it()
-> Result<(), Box<dyn std::error::Error>> {
    // given
    let url: RepoUrl = UNREACHABLE_URL.parse()?;
    let cancelled = AtomicBool::new(false);
    let Err(source) = remote_branches(&url, None, &cancelled) else {
        return Err("connecting to a port nothing listens on succeeded".into());
    };
    let error = ServerError::git(source);

    // when
    let response = error.into_response();

    // then
    assert_eq!(response.status(), StatusCode::BAD_GATEWAY);
    let body = response.into_body().collect().await?.to_bytes();
    let decoded = ErrorResponse::decode(body)?;
    assert!(decoded.message.contains(UNREACHABLE_URL));
    let location = decoded
        .location
        .ok_or("the error response has no location")?;
    assert!(location.file.ends_with("remote_branches.rs"));
    Ok(())
}
