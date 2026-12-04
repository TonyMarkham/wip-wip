//! A request sent with `LocalSocketClient` reaches an axum router served
//! through `LocalSocketListener`, over a real local socket.

use axum_interprocess::{LocalSocketClient, LocalSocketListener};

use axum::{Router, routing::get};
use bytes::Bytes;
use http_body_util::Full;
use hyper::{Request, StatusCode};
use interprocess::local_socket::{
    ListenerOptions, Name, tokio::Stream, traits::tokio::Stream as _,
};
use std::error::Error;

const PATH: &str = "/ping";
const BODY: &str = "pong";

/// A socket name no other test run uses: the process ID is part of it.
#[cfg(windows)]
fn socket_name() -> std::io::Result<Name<'static>> {
    interprocess::local_socket::ToNsName::to_ns_name::<interprocess::local_socket::GenericNamespaced>(
        format!("axum-interprocess-test-{}", std::process::id()),
    )
}

/// A socket name no other test run uses: the process ID is part of it.
#[cfg(unix)]
fn socket_name() -> std::io::Result<Name<'static>> {
    interprocess::local_socket::ToFsName::to_fs_name::<interprocess::local_socket::GenericFilePath>(
        std::env::temp_dir().join(format!(
            "axum-interprocess-test-{}.sock",
            std::process::id()
        )),
    )
}

#[tokio::test]
async fn given_a_served_router_when_the_client_sends_a_request_then_the_router_answers()
-> Result<(), Box<dyn Error>> {
    // given
    let name = socket_name()?;
    let listener = LocalSocketListener::from(
        ListenerOptions::new()
            .name(name.clone())
            .try_overwrite(true)
            .create_tokio()?,
    );
    let router = Router::new().route(PATH, get(|| async { BODY }));
    let server = tokio::spawn(async move { axum::serve(listener, router).await });
    let mut client = LocalSocketClient::handshake(Stream::connect(name).await?).await?;

    // when
    let response = client
        .send(Request::get(PATH).body(Full::new(Bytes::new()))?)
        .await?;

    // then
    assert_eq!(response.status(), StatusCode::OK);
    assert_eq!(response.body(), BODY.as_bytes());
    server.abort();
    Ok(())
}
