use crate::WipClientError;

// ---------------------------------------------------------------------------------------------- //

use wip_proto::{HealthResponse, HealthStatus};

use std::fmt;

/// The server's answer to /health, validated.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct HealthReport {
    status: HealthStatus,
    server_version: String,
}

impl TryFrom<HealthResponse> for HealthReport {
    type Error = WipClientError;

    fn try_from(response: HealthResponse) -> Result<Self, Self::Error> {
        let status = HealthStatus::try_from(response.status).map_err(|e| {
            WipClientError::protocol(format!("failed to read the /health status: {e}"))
        })?;
        Ok(Self {
            status,
            server_version: response.server_version,
        })
    }
}

impl fmt::Display for HealthReport {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let status = match self.status {
            HealthStatus::Serving => "serving",
            HealthStatus::Unspecified => "unspecified",
        };
        write!(f, "/health: {status} (wip-server {})", self.server_version)
    }
}
