use crate::ServerError;

use proto::ErrorResponse;

use axum::{http::StatusCode, response::IntoResponse as _};
use http_body_util::BodyExt as _;
use prost::Message as _;

const MESSAGE: &str = "git@example.com is not an SSH repository URL";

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
async fn given_a_git_error_when_it_becomes_a_response_then_the_client_gets_502() {
    // given
    let error = ServerError::git("failed to connect");

    // when
    let response = error.into_response();

    // then
    assert_eq!(response.status(), StatusCode::BAD_GATEWAY);
}
