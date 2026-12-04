use std::sync::{
    Arc,
    atomic::{AtomicBool, Ordering},
};

/// What a libgit2 callback answers when it stops because the flag is set.
pub(crate) const CANCELLED_MESSAGE: &str = "the request was cancelled because its client went away";

/// Tells blocking work that the request which started it has gone away.
///
/// axum gives a handler no "client disconnected" event: it just drops the
/// handler's future. A guard the handler holds is dropped with it, and its
/// `Drop` sets the flag the blocking work checks.
///
/// When the request finishes normally, the guard drops after the work has
/// returned, so setting the flag then has no effect.
#[derive(Debug)]
pub(crate) struct CancelOnDrop {
    cancelled: Arc<AtomicBool>,
}

impl CancelOnDrop {
    #[must_use]
    pub(crate) fn new() -> Self {
        Self {
            cancelled: Arc::new(AtomicBool::new(false)),
        }
    }

    /// The flag this guard sets when it is dropped, for the blocking work
    /// to check.
    #[must_use]
    pub(crate) fn flag(&self) -> Arc<AtomicBool> {
        Arc::clone(&self.cancelled)
    }
}

impl Drop for CancelOnDrop {
    fn drop(&mut self) {
        // Nothing else is published through this flag, so Relaxed is enough.
        self.cancelled.store(true, Ordering::Relaxed);
    }
}
