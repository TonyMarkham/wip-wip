use crate::{CommonError, CommonResult};

use std::{io, os::windows::process::CommandExt as _, path::Path, process::Command};

// Process creation flags, from Microsoft's "Process Creation Flags" docs.
/// No console window.
const DETACHED_PROCESS: u32 = 0x0000_0008;
/// Ctrl+C in the terminal doesn't reach the server.
const CREATE_NEW_PROCESS_GROUP: u32 = 0x0000_0200;
/// Outside the terminal's job, so closing the terminal doesn't end it.
const CREATE_BREAKAWAY_FROM_JOB: u32 = 0x0100_0000;

/// Starts `cmd` with no console window and, where allowed, outside the
/// terminal's job, so closing the terminal doesn't take the server down.
///
/// # Errors
///
/// [`CommonError::Spawn`] when the process can't be started.
pub fn spawn_detached(cmd: &mut Command) -> CommonResult<()> {
    cmd.creation_flags(DETACHED_PROCESS | CREATE_NEW_PROCESS_GROUP | CREATE_BREAKAWAY_FROM_JOB);
    match cmd.spawn() {
        Ok(_) => Ok(()),
        // The terminal's job forbids breakaway. Start the server inside it;
        // it then dies with the terminal. (herdr starts it through WMI here.)
        Err(e) if e.kind() == io::ErrorKind::PermissionDenied => {
            cmd.creation_flags(DETACHED_PROCESS | CREATE_NEW_PROCESS_GROUP);
            cmd.spawn().map(drop).map_err(|e| spawn_error(cmd, &e))
        }
        Err(e) => Err(spawn_error(cmd, &e)),
    }
}

#[track_caller]
fn spawn_error(cmd: &Command, e: &io::Error) -> CommonError {
    CommonError::spawn(format!(
        "failed to start {}: {e}",
        Path::new(cmd.get_program()).display()
    ))
}
