use crate::{CommonError, CommonResult};

use std::{io, os::unix::process::CommandExt as _, process::Command};

/// What `setsid` returns when it fails (POSIX `setsid(2)`).
const SETSID_FAILED: libc::pid_t = -1;

/// Starts `cmd` in a new session, so closing the terminal (which sends
/// SIGHUP to the session) doesn't take the server down.
///
/// # Errors
///
/// [`CommonError::Spawn`] when the process can't be started.
pub fn spawn_detached(cmd: &mut Command) -> CommonResult<()> {
    let new_session = || {
        // SAFETY: setsid takes no arguments and only changes this (child)
        // process's session.
        if unsafe { libc::setsid() } == SETSID_FAILED {
            Err(io::Error::last_os_error())
        } else {
            Ok(())
        }
    };
    // SAFETY: pre_exec runs between fork and exec, where only
    // async-signal-safe calls are allowed. setsid is one.
    unsafe { cmd.pre_exec(new_session) };
    cmd.spawn().map(drop).map_err(|e| {
        CommonError::spawn(format!(
            "failed to start {}: {e}",
            std::path::Path::new(cmd.get_program()).display()
        ))
    })
}
