use crate::{ServerError, ServerResult};

use std::fs::{File, OpenOptions, TryLockError};

/// File in the state folder that only the running server holds locked.
const LOCK_FILE_NAME: &str = "server.lock";

/// Proof that this process is the user's only server.
///
/// The OS releases the lock if the process dies (`LockFileEx` on Windows,
/// `flock` on Unix), so a crash never leaves it stuck.
#[derive(Debug)]
pub(crate) struct ServerLock {
    _file: File,
}

impl ServerLock {
    /// Takes the lock, or returns `None` when another server holds it.
    pub(crate) fn acquire() -> ServerResult<Option<Self>> {
        let path = common::state_dir()
            .map_err(|e| ServerError::lock(format!("failed to find the state folder: {e}")))?
            .join(LOCK_FILE_NAME);
        // Not truncating: another process may hold this file locked.
        let file = OpenOptions::new()
            .create(true)
            .write(true)
            .truncate(false)
            .open(&path)
            .map_err(|e| ServerError::lock(format!("failed to open {}: {e}", path.display())))?;
        match file.try_lock() {
            Ok(()) => Ok(Some(Self { _file: file })),
            Err(TryLockError::WouldBlock) => Ok(None),
            Err(TryLockError::Error(e)) => Err(ServerError::lock(format!(
                "failed to lock {}: {e}",
                path.display()
            ))),
        }
    }
}
