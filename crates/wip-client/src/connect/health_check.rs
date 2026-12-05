use crate::{WipClientError, WipClientResult, connect::HealthReport};

// ---------------------------------------------------------------------------------------------- //

use wip_proto::{Envelope, FramedStream, HealthRequest, Payload, RequestId};
use wip_transport::ProxyStream;

/// Calls the server's /health route over the proxy's byte stream.
#[derive(Debug)]
pub(crate) struct HealthCheck {
    framed: FramedStream<ProxyStream>,
}

impl HealthCheck {
    /// Builds a health check that talks through `stream`.
    pub(crate) const fn new(stream: ProxyStream) -> Self {
        Self {
            framed: FramedStream::new(stream),
        }
    }

    /// Sends one /health request, reads its response, then closes the proxy.
    pub(crate) fn run(mut self) -> WipClientResult<HealthReport> {
        let id = RequestId::FIRST;
        let request = Envelope {
            id: id.into(),
            payload: Some(Payload::HealthRequest(HealthRequest {})),
        };
        self.framed.write_envelope(&request).map_err(|e| {
            WipClientError::protocol(format!("failed to send the /health request {id}: {e}"))
        })?;

        let response = self
            .framed
            .read_envelope()
            .map_err(|e| {
                WipClientError::protocol(format!(
                    "failed to read the response to request {id}: {e}"
                ))
            })?
            .ok_or_else(|| {
                WipClientError::protocol(format!(
                    "failed to read the response to request {id}: the server closed the \
                     connection without answering"
                ))
            })?;

        self.framed
            .into_inner()
            .finish()
            .map_err(|e| WipClientError::transport(format!("failed to close the proxy: {e}")))?;

        let response_id = RequestId::try_from(response.id).map_err(|e| {
            WipClientError::protocol(format!("failed to match the response to request {id}: {e}"))
        })?;
        if response_id != id {
            return Err(WipClientError::protocol(format!(
                "failed to match the response to request {id}: it answers request {response_id}"
            )));
        }

        match response.payload {
            Some(Payload::HealthResponse(health)) => HealthReport::try_from(health),
            Some(Payload::HealthRequest(_)) => Err(WipClientError::protocol(format!(
                "failed to read the response to request {id}: the server sent a health request \
                 instead"
            ))),
            None => Err(WipClientError::protocol(format!(
                "failed to read the response to request {id}: it has no payload"
            ))),
        }
    }
}
