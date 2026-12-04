use crate::{
    CommonError, CommonResult,
    app::{APP_NAME, LOCAL_DIRECTORY},
};

use std::{
    fs::{DirBuilder, Permissions},
    os::unix::fs::{DirBuilderExt as _, PermissionsExt as _},
    path::PathBuf,
};

/// Owner may read, write and enter; nobody else may do anything.
const OWNER_ONLY: u32 = 0o700;

/// `~/.local/wip-wip`. Holds the lock file and the socket. Unlike
/// `$XDG_RUNTIME_DIR` it survives logout, so a running server's socket is
/// never deleted out from under it. Only you can enter it (mode 0700).
///
/// # Errors
///
/// [`CommonError::StateDir`] when the home folder can't be found, or the folder
/// can't be created or restricted.
pub fn state_dir() -> CommonResult<PathBuf> {
    let home = std::env::home_dir()
        .ok_or_else(|| CommonError::state_dir("cannot find your home folder"))?;
    let dir = home.join(LOCAL_DIRECTORY).join(APP_NAME);
    DirBuilder::new()
        .recursive(true)
        .mode(OWNER_ONLY)
        .create(&dir)
        .map_err(|e| CommonError::state_dir(format!("failed to create {}: {e}", dir.display())))?;
    // mode() is reduced by the umask and only applies when the folder is new,
    // so set the permissions again explicitly.
    std::fs::set_permissions(&dir, Permissions::from_mode(OWNER_ONLY)).map_err(|e| {
        CommonError::state_dir(format!(
            "failed to restrict {} to its owner: {e}",
            dir.display()
        ))
    })?;
    Ok(dir)
}
