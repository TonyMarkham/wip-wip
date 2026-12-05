use crate::{WipClientError, WipClientResult};

use wip_constants::{
    BUILD_ID_HEX_DIGITS, INSTALL_ROOT, PROFILE_DIR, SERVER_BINARY_NAME, TARGET_DIR, WORKSPACE_ROOT,
    WSL_SERVER_TARGET,
};

use std::{
    fs,
    hash::{DefaultHasher, Hasher},
    path::{Path, PathBuf},
};

/// The server binary built for [`SERVER_TARGET`] in the workspace's release output folder.
///
/// Each build is installed into a folder named after a hash of its bytes, so a rebuilt server is
/// installed again, and an unchanged one is not.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct ServerBinary {
    path: PathBuf,
    build_id: u64,
}

impl ServerBinary {
    /// Reads the server binary and hashes it.
    pub(crate) fn locate() -> WipClientResult<Self> {
        let path = Path::new(WORKSPACE_ROOT)
            .join(TARGET_DIR)
            .join(WSL_SERVER_TARGET)
            .join(PROFILE_DIR)
            .join(SERVER_BINARY_NAME);
        let bytes = fs::read(&path).map_err(|e| {
            WipClientError::server_binary(format!(
                "failed to read the server binary {}: {e}; build it with `cargo build --release \
                 --target {WSL_SERVER_TARGET} -p {SERVER_BINARY_NAME}`",
                path.display()
            ))
        })?;

        // The hash only names the install folder. If a Rust release changes `DefaultHasher`, the
        // same build gets a new name and is installed once more, which is harmless.
        let mut hasher = DefaultHasher::new();
        hasher.write(&bytes);
        Ok(Self {
            path,
            build_id: hasher.finish(),
        })
    }

    /// The binary on Windows.
    pub(crate) fn path(&self) -> &Path {
        &self.path
    }

    /// Where this build is installed in the distro, relative to the user's home.
    pub(crate) fn install_path(&self) -> String {
        format!(
            "{INSTALL_ROOT}/{:0width$x}/{SERVER_BINARY_NAME}",
            self.build_id,
            width = BUILD_ID_HEX_DIGITS
        )
    }
}
