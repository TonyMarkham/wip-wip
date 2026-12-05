use crate::server::error::{Error, Result};

use std::path::{Path, PathBuf};

/// Holds this process's pid in a file for as long as it lives, and removes
/// the file on drop unless another server has written its own pid since.
#[derive(Debug)]
pub(crate) struct PidFile {
    path: PathBuf,
    pid: u32,
}

impl PidFile {
    /// Writes this process's pid to `path`.
    pub(crate) fn create(path: &Path) -> Result<Self> {
        let pid = std::process::id();
        std::fs::write(path, format!("{pid}\n")).map_err(|e| {
            Error::pid_file(format!("writing pid file {} failed: {e}", path.display()))
        })?;
        Ok(Self {
            path: path.to_path_buf(),
            pid,
        })
    }
}

impl Drop for PidFile {
    fn drop(&mut self) {
        let path = self.path.display();
        match std::fs::read_to_string(&self.path) {
            Ok(contents) if contents.trim().parse::<u32>() == Ok(self.pid) => {
                if let Err(error) = std::fs::remove_file(&self.path) {
                    tracing::warn!(%path, %error, "removing pid file failed");
                }
            }
            Ok(_) => tracing::info!(%path, "pid file belongs to another server, leaving it"),
            Err(error) => tracing::warn!(%path, %error, "reading pid file failed"),
        }
    }
}
