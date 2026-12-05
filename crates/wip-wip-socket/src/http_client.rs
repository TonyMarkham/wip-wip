use crate::{Error, Result};

use bytes::Bytes;
use http::{HeaderValue, Request, Response, header::HOST};
use http_body_util::{BodyExt, Full};
use hyper::client::conn::http1::{SendRequest, handshake};
use hyper_util::rt::TokioIo;
use tokio::io::{AsyncRead, AsyncWrite};

/// Host sent when a request has none: a Unix socket or SSH channel has no
/// host name, but HTTP/1.1 requires the header (RFC 9112, section 3.2).
const DEFAULT_HOST: HeaderValue = HeaderValue::from_static("localhost");

/// An HTTP/1.1 client over one async stream.
///
/// It sends one request at a time (`send` takes `&mut self`) and returns each
/// response with its whole body. The connection runs on its own tokio task,
/// which ends when the client is dropped.
#[derive(Debug)]
pub struct HttpClient {
    sender: SendRequest<Full<Bytes>>,
}

impl HttpClient {
    /// Performs the HTTP/1.1 handshake over `stream` and spawns the
    /// connection on its own tokio task.
    ///
    /// Must be called from inside a tokio runtime.
    ///
    /// # Errors
    ///
    /// Returns [`Error::Handshake`] when the handshake fails.
    pub async fn connect<S>(stream: S) -> Result<Self>
    where
        S: AsyncRead + AsyncWrite + Unpin + Send + 'static,
    {
        let (sender, connection) = handshake(TokioIo::new(stream))
            .await
            .map_err(|e| Error::handshake(format!("http/1.1 handshake failed: {e}")))?;

        tokio::spawn(async move {
            if let Err(error) = connection.await {
                tracing::warn!(%error, "http connection ended with an error");
            }
        });

        Ok(Self { sender })
    }

    /// Sends `request` and returns the response with its whole body.
    ///
    /// Adds a `Host: localhost` header when the request has none.
    ///
    /// # Errors
    ///
    /// Returns [`Error::Request`] when the connection is closed or the
    /// request fails, and [`Error::Body`] when the body cannot be read.
    pub async fn send(&mut self, mut request: Request<Full<Bytes>>) -> Result<Response<Bytes>> {
        if !request.headers().contains_key(HOST) {
            request.headers_mut().insert(HOST, DEFAULT_HOST);
        }
        let target = format!("{} {}", request.method(), request.uri());

        self.sender
            .ready()
            .await
            .map_err(|e| Error::request(format!("connection closed before {target}: {e}")))?;
        let response = self
            .sender
            .send_request(request)
            .await
            .map_err(|e| Error::request(format!("{target} failed: {e}")))?;

        let (parts, body) = response.into_parts();
        let body = body
            .collect()
            .await
            .map_err(|e| Error::body(format!("reading the body of {target} failed: {e}")))?
            .to_bytes();

        Ok(Response::from_parts(parts, body))
    }
}
