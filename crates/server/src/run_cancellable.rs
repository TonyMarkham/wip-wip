use crate::{ServerError, ServerResult, cancel_on_drop::CancelOnDrop};

use std::sync::atomic::{AtomicBool, Ordering};

/// Runs blocking `work` off the async threads, and tells it to stop once
/// the request that started it goes away.
///
/// `work` gets the flag to check. [`CancelOnDrop`] sets it when this future
/// is dropped, which axum does to a handler whose client disconnects. The
/// current span follows the work onto the blocking thread, so its logs keep
/// the request's fields.
///
/// # Errors
///
/// [`ServerError::Task`] when the blocking task stops before it finishes,
/// which it does when `work` panics.
pub(crate) async fn run_cancellable<T, F>(work: F) -> ServerResult<T>
where
    F: FnOnce(&AtomicBool) -> T + Send + 'static,
    T: Send + 'static,
{
    // Held across the await below, so it drops with this future.
    let cancel = CancelOnDrop::new();
    let cancelled = cancel.flag();
    let span = tracing::Span::current();
    tokio::task::spawn_blocking(move || {
        let _entered = span.enter();
        let outcome = work(&cancelled);
        if cancelled.load(Ordering::Relaxed) {
            tracing::info!(
                "the client went away before the blocking work finished, so its result is dropped"
            );
        }
        outcome
    })
    .await
    .map_err(|e| ServerError::task(format!("the blocking task stopped before finishing: {e}")))
}
