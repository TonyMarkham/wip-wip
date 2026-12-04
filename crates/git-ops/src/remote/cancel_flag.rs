use std::sync::atomic::{AtomicBool, Ordering};

/// What a libgit2 callback answers when it stops because the flag is set.
/// The caller reads the flag instead of this message.
const CANCELLED_MESSAGE: &str = "the git work was cancelled";

/// The caller's request to stop, read at libgit2's callbacks.
#[derive(Debug, Clone, Copy)]
pub(crate) struct CancelFlag<'a> {
    flag: &'a AtomicBool,
}

impl<'a> CancelFlag<'a> {
    #[must_use]
    pub(crate) fn new(flag: &'a AtomicBool) -> Self {
        Self { flag }
    }

    /// True once the caller has asked the work to stop.
    #[must_use]
    pub(crate) fn is_set(self) -> bool {
        // Nothing else is published through this flag, so Relaxed is enough.
        self.flag.load(Ordering::Relaxed)
    }

    /// For a libgit2 callback: the error that stops libgit2 once the flag
    /// is set.
    ///
    /// # Errors
    ///
    /// A `git2::Error` when the flag is set.
    pub(crate) fn check(self) -> Result<(), git2::Error> {
        if self.is_set() {
            return Err(git2::Error::from_str(CANCELLED_MESSAGE));
        }
        Ok(())
    }
}
