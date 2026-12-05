use crate::HttpClient;

use bytes::Bytes;
use http::{HeaderValue, Request, Response, header::HOST};
use http_body_util::Full;
use hyper::{body::Incoming, server::conn::http1, service::service_fn};
use hyper_util::rt::TokioIo;
use std::convert::Infallible;
use tokio::io::duplex;

const DUPLEX_BUFFER: usize = 64 * 1024;

/// Starts a server on an in-memory stream that answers every request with
/// its `Host` header, and returns a client connected to it.
async fn connect_to_host_echo_server() -> HttpClient {
    let (client_io, server_io) = duplex(DUPLEX_BUFFER);
    tokio::spawn(async move {
        let service = service_fn(|request: Request<Incoming>| async move {
            let host = request
                .headers()
                .get(HOST)
                .map(|value| Bytes::copy_from_slice(value.as_bytes()))
                .unwrap_or_default();
            Ok::<_, Infallible>(Response::new(Full::new(host)))
        });
        http1::Builder::new()
            .serve_connection(TokioIo::new(server_io), service)
            .await
    });
    HttpClient::connect(client_io).await.unwrap()
}

#[tokio::test]
async fn given_request_without_host_when_sent_then_localhost_is_added() {
    // given
    let mut client = connect_to_host_echo_server().await;
    let request = Request::get("/health").body(Full::default()).unwrap();

    // when
    let response = client.send(request).await.unwrap();

    // then
    assert_eq!(response.body(), &Bytes::from_static(b"localhost"));
}

#[tokio::test]
async fn given_request_with_host_when_sent_then_host_is_kept() {
    // given
    let mut client = connect_to_host_echo_server().await;
    let mut request = Request::get("/health").body(Full::default()).unwrap();
    request
        .headers_mut()
        .insert(HOST, HeaderValue::from_static("example"));

    // when
    let response = client.send(request).await.unwrap();

    // then
    assert_eq!(response.body(), &Bytes::from_static(b"example"));
}

#[tokio::test]
async fn given_one_client_when_two_requests_are_sent_then_both_succeed() {
    // given
    let mut client = connect_to_host_echo_server().await;

    // when
    let first = client
        .send(Request::get("/a").body(Full::default()).unwrap())
        .await
        .unwrap();
    let second = client
        .send(Request::get("/b").body(Full::default()).unwrap())
        .await
        .unwrap();

    // then
    assert!(first.status().is_success());
    assert!(second.status().is_success());
}
