use crate::{WipClientError, WipClientResult};

// ---------------------------------------------------------------------------------------------- //

use std::{
    fs,
    hash::{DefaultHasher, Hasher},
    path::{Path, PathBuf},
};

/// The workspace root: this crate lives in `crates/wip-client`, two folders below it.
const WORKSPACE_ROOT: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../..");

/// Cargo's output folder, in the workspace root.
const TARGET_DIR: &str = "target";

/// The target the server is cross-compiled for. musl links it statically, so it runs in any
/// x86_64 distro.
const SERVER_TARGET: &str = "x86_64-unknown-linux-musl";

/// The output folder of the release profile, inside the target's folder.
const PROFILE_DIR: &str = "release";

/// The server binary's file name, locally and in the distro.
const SERVER_BINARY_NAME: &str = "wip-server";

/// The folder, relative to the distro user's home, that holds one folder per installed build.
const INSTALL_ROOT: &str = ".wip/server";

/// The number of hex digits in a `u64`, so every build id has the same width.
const BUILD_ID_HEX_DIGITS: usize = 16;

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
            .join(SERVER_TARGET)
            .join(PROFILE_DIR)
            .join(SERVER_BINARY_NAME);
        let bytes = fs::read(&path).map_err(|e| {
            WipClientError::server_binary(format!(
                "failed to read the server binary {}: {e}; build it with `cargo build --release \
                 --target {SERVER_TARGET} -p {SERVER_BINARY_NAME}`",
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
