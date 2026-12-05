use crate::server::HealthStatus;

use axum::Json;
use serde::Serialize;

/// Package version plus the git short hash from `build.rs`. The client
/// replaces a running server whose version differs from the one it expects.
pub(crate) const VERSION: &str = concat!(env!("CARGO_PKG_VERSION"), "+", env!("WIP_WIP_GIT_HASH"));

/// Body of `GET /health`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub(crate) struct Health {
    pub(crate) status: HealthStatus,
    pub(crate) version: &'static str,
    pub(crate) pid: u32,
}

impl Health {
    /// The health of this process.
    pub(crate) fn current() -> Self {
        Self {
            status: HealthStatus::Ok,
            version: VERSION,
            pid: std::process::id(),
        }
    }
}

/// Handler for `GET /health`.
pub(crate) async fn get_health() -> Json<Health> {
    Json(Health::current())
}
