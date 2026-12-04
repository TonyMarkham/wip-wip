use crate::{
    CommonError, CommonResult,
    app::{APP_NAME, LOCAL_DIRECTORY},
};

use std::path::PathBuf;

/// `~/.local/wip-wip` (`C:\Users\<you>\.local\wip-wip`), which holds the
/// lock file.
///
/// # Errors
///
/// [`CommonError::StateDir`] when the home folder can't be found or the folder
/// can't be created.
pub fn state_dir() -> CommonResult<PathBuf> {
    let home = std::env::home_dir()
        .ok_or_else(|| CommonError::state_dir("cannot find your home folder"))?;
    let dir = home.join(LOCAL_DIRECTORY).join(APP_NAME);
    std::fs::create_dir_all(&dir)
        .map_err(|e| CommonError::state_dir(format!("failed to create {}: {e}", dir.display())))?;
    Ok(dir)
}
