use serde::Serialize;

/// The `status` field of `GET /health`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub(crate) enum HealthStatus {
    /// The server is up and answering.
    Ok,
}
