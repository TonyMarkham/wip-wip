use crate::{
    error::{Error, Result},
    server_config::ServerConfig,
    wsl_config::WslConfig,
};

use serde::Deserialize;
use std::path::Path;

/// The config file, read from the directory `wip-wip` runs in (the repo root
/// for now).
pub(crate) const CONFIG_FILE: &str = "wip-wip.toml";

/// Contents of [`CONFIG_FILE`].
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Config {
    pub(crate) wsl: WslConfig,
    pub(crate) server: ServerConfig,
}

impl Config {
    /// Reads and parses the config file at `path`.
    pub(crate) fn load(path: &Path) -> Result<Self> {
        let text = std::fs::read_to_string(path)
            .map_err(|e| Error::config(format!("reading {} failed: {e}", path.display())))?;
        Self::from_toml(&text, path)
    }

    /// Parses `text`, read from `path`.
    pub(crate) fn from_toml(text: &str, path: &Path) -> Result<Self> {
        toml::from_str(text)
            .map_err(|e| Error::config(format!("parsing {} failed: {e}", path.display())))
    }
}
