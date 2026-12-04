use crate::{AxumInterprocessError, AxumInterprocessResult};

use bytes::Bytes;
use http_body_util::{BodyExt as _, Full};
use hyper::{
    Request, Response,
    client::conn::http1::SendRequest,
    header::{HOST, HeaderValue},
};
use hyper_util::rt::TokioIo;
use interprocess::local_socket::tokio::Stream;

/// HTTP/1.1 requires a `Host` header on every request (RFC 9112, section
/// 3.2). A local socket has no host name, so this fixed placeholder is sent.
const LOCAL_HOST: &str = "localhost";

/// An HTTP/1.1 connection to a server that listens through a
/// [`LocalSocketListener`](crate::LocalSocketListener).
#[derive(Debug)]
pub struct LocalSocketClient {
    sender: SendRequest<Full<Bytes>>,
}

impl LocalSocketClient {
    /// Starts HTTP/1.1 on an already connected local socket stream.
    ///
    /// The connection itself runs on a tokio task, which ends when this
    /// client is dropped.
    ///
    /// # Errors
    ///
    /// [`AxumInterprocessError::Handshake`] when HTTP/1.1 can't be started on the stream.
    pub async fn handshake(stream: Stream) -> AxumInterprocessResult<Self> {
        let (sender, connection) = hyper::client::conn::http1::handshake(TokioIo::new(stream))
            .await
            .map_err(|e| {
                AxumInterprocessError::handshake(format!(
                    "http/1.1 handshake over the local socket failed: {e}"
                ))
            })?;
        tokio::spawn(async move {
            if let Err(e) = connection.await {
                tracing::warn!(error = %e, "the local socket http connection ended with an error");
            }
        });
        Ok(Self { sender })
    }

    /// Sends one request and returns the response with its whole body.
    ///
    /// Adds a `Host` header when the request has none.
    ///
    /// # Errors
    ///
    /// - [`AxumInterprocessError::Send`] when the connection can't take the request, or no
    ///   response comes back.
    /// - [`AxumInterprocessError::ReadBody`] when the response body can't be read.
    pub async fn send(
        &mut self,
        mut request: Request<Full<Bytes>>,
    ) -> AxumInterprocessResult<Response<Bytes>> {
        let path = request.uri().path().to_owned();
        request
            .headers_mut()
            .entry(HOST)
            .or_insert(HeaderValue::from_static(LOCAL_HOST));
        self.sender.ready().await.map_err(|e| {
            AxumInterprocessError::send(format!(
                "the connection can't take the {path} request: {e}"
            ))
        })?;
        let response =
            self.sender.send_request(request).await.map_err(|e| {
                AxumInterprocessError::send(format!("the {path} request failed: {e}"))
            })?;
        let (parts, body) = response.into_parts();
        let body = body
            .collect()
            .await
            .map_err(|e| {
                AxumInterprocessError::read_body(format!(
                    "reading the {path} response body failed: {e}"
                ))
            })?
            .to_bytes();
        Ok(Response::from_parts(parts, body))
    }
}
