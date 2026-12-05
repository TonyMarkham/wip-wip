use crate::{WipServerError, WipServerResult};

// ---------------------------------------------------------------------------------------------- //

use wip_proto::{Envelope, FramedStream, HealthResponse, HealthStatus, Payload, RequestId};

use std::os::unix::net::UnixStream;

/// The version of this server binary, reported by the /health route.
const SERVER_VERSION: &str = env!("CARGO_PKG_VERSION");

/// One client connection: reads request envelopes and writes their responses until the client
/// closes the connection.
#[derive(Debug)]
pub(crate) struct Connection {
    framed: FramedStream<UnixStream>,
}

impl Connection {
    /// Wraps an accepted `stream`.
    pub(crate) const fn new(stream: UnixStream) -> Self {
        Self {
            framed: FramedStream::new(stream),
        }
    }

    /// Answers requests until the client closes the connection.
    pub(crate) fn serve(mut self) -> WipServerResult<()> {
        while let Some(request) = self
            .framed
            .read_envelope()
            .map_err(|e| WipServerError::protocol(format!("failed to read a request: {e}")))?
        {
            let Some(response) = respond(request) else {
                continue;
            };
            self.framed.write_envelope(&response).map_err(|e| {
                WipServerError::protocol(format!(
                    "failed to write the response to request {}: {e}",
                    response.id
                ))
            })?;
        }

        tracing::debug!("client closed the connection");
        Ok(())
    }
}

/// Builds the response to `request`, or `None` when the request is not one the server answers.
fn respond(request: Envelope) -> Option<Envelope> {
    let id = match RequestId::try_from(request.id) {
        Ok(id) => id,
        Err(e) => {
            tracing::warn!(error = %e, "ignoring a request");
            return None;
        }
    };

    match request.payload {
        Some(Payload::HealthRequest(_)) => {
            tracing::debug!(%id, "answering /health");
            Some(Envelope {
                id: id.into(),
                payload: Some(Payload::HealthResponse(HealthResponse {
                    status: HealthStatus::Serving.into(),
                    server_version: SERVER_VERSION.to_owned(),
                })),
            })
        }
        Some(Payload::HealthResponse(_)) => {
            tracing::warn!(%id, "ignoring a health response sent to the server");
            None
        }
        None => {
            tracing::warn!(%id, "ignoring an envelope with no payload");
            None
        }
    }
}
