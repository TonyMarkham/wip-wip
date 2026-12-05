use crate::health_status::HealthStatus;

use serde::Deserialize;
use std::fmt;

/// Body of the server's `GET /health`.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub(crate) struct Health {
    pub(crate) status: HealthStatus,
    pub(crate) version: String,
    pub(crate) pid: u32,
}

impl fmt::Display for Health {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "{}, version {}, pid {}",
            self.status, self.version, self.pid
        )
    }
}
