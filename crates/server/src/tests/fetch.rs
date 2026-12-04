use crate::routes::fetch;

use proto::FetchRequest;

use axum::{http::StatusCode, response::IntoResponse as _};
use axum_extra::protobuf::Protobuf;
use std::error::Error;

const ORIGIN: &str = "origin";
/// A folder name no test machine has in its temporary folder.
const MISSING_FOLDER: &str = "wip-wip-tests-no-such-repository";

/// The status `fetch` answers `request` with, when it fails.
async fn failure_status(request: FetchRequest) -> Result<StatusCode, Box<dyn Error>> {
    match fetch(Ok(Protobuf(request))).await {
        Ok(_) => Err("the fetch succeeded".into()),
        Err(e) => Ok(e.into_response().status()),
    }
}

#[tokio::test]
async fn given_a_relative_repo_path_when_fetched_then_the_client_gets_400()
-> Result<(), Box<dyn Error>> {
    // given
    let request = FetchRequest {
        repo_path: "repos/wip-wip".to_owned(),
        remote: ORIGIN.to_owned(),
        login: None,
    };

    // when
    let status = failure_status(request).await?;

    // then
    assert_eq!(status, StatusCode::BAD_REQUEST);
    Ok(())
}

#[tokio::test]
async fn given_an_invalid_remote_name_when_fetched_then_the_client_gets_400()
-> Result<(), Box<dyn Error>> {
    // given
    let path = std::env::temp_dir().join(MISSING_FOLDER);
    let request = FetchRequest {
        repo_path: path
            .to_str()
            .ok_or("the temporary folder isn't UTF-8")?
            .to_owned(),
        remote: "two..dots".to_owned(),
        login: None,
    };

    // when
    let status = failure_status(request).await?;

    // then
    assert_eq!(status, StatusCode::BAD_REQUEST);
    Ok(())
}

#[tokio::test]
async fn given_a_path_with_no_repository_when_fetched_then_the_client_gets_404()
-> Result<(), Box<dyn Error>> {
    // given
    let path = std::env::temp_dir().join(MISSING_FOLDER);
    let request = FetchRequest {
        repo_path: path
            .to_str()
            .ok_or("the temporary folder isn't UTF-8")?
            .to_owned(),
        remote: ORIGIN.to_owned(),
        login: None,
    };

    // when
    let status = failure_status(request).await?;

    // then
    assert_eq!(status, StatusCode::NOT_FOUND);
    Ok(())
}
