use crate::run_cancellable::run_cancellable;

use std::{
    sync::{
        atomic::{AtomicBool, Ordering},
        mpsc,
    },
    thread,
    time::{Duration, Instant},
};

/// How long the work waits for its flag before giving up, so a broken
/// guard fails the test instead of hanging it.
const FLAG_TIMEOUT: Duration = Duration::from_secs(5);
/// How often the work looks at its flag.
const POLL_INTERVAL: Duration = Duration::from_millis(10);

#[tokio::test]
async fn given_work_when_run_then_its_result_comes_back_and_the_flag_was_not_set()
-> Result<(), Box<dyn std::error::Error>> {
    // given
    let work = |cancelled: &AtomicBool| cancelled.load(Ordering::Relaxed);

    // when
    let saw_cancel = run_cancellable(work).await?;

    // then
    assert!(!saw_cancel);
    Ok(())
}

/// What axum does to a handler whose client disconnects: the future running
/// the work is dropped before the work finishes.
#[tokio::test(flavor = "multi_thread")]
async fn given_running_work_when_its_future_is_dropped_then_the_work_sees_the_flag()
-> Result<(), Box<dyn std::error::Error>> {
    // given
    let (started_sender, started) = mpsc::channel();
    let (seen_sender, seen) = mpsc::channel();
    let task = tokio::spawn(run_cancellable(move |cancelled: &AtomicBool| {
        let _sent = started_sender.send(());
        let deadline = Instant::now() + FLAG_TIMEOUT;
        while !cancelled.load(Ordering::Relaxed) && Instant::now() < deadline {
            thread::sleep(POLL_INTERVAL);
        }
        let _sent = seen_sender.send(cancelled.load(Ordering::Relaxed));
    }));
    tokio::task::spawn_blocking(move || started.recv_timeout(FLAG_TIMEOUT)).await??;

    // when
    task.abort();
    let seen = tokio::task::spawn_blocking(move || seen.recv_timeout(FLAG_TIMEOUT)).await??;

    // then
    assert!(seen);
    Ok(())
}
