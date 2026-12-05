use serde::Deserialize;
use std::path::PathBuf;

/// The `[server]` table.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct ServerConfig {
    /// The cross-compiled `wip-wip-server` binary to upload.
    pub(crate) binary: PathBuf,
}
