use serde::Deserialize;
use std::{num::NonZeroU16, path::PathBuf};

/// The `[wsl]` table: how to log in to the distro's sshd.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct WslConfig {
    /// The distro's default user.
    pub(crate) user: String,
    /// Private key that user's `authorized_keys` accepts.
    pub(crate) key: PathBuf,
    /// Port the distro's sshd listens on.
    pub(crate) port: NonZeroU16,
}
