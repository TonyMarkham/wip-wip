use crate::cancel_on_drop::CancelOnDrop;

use std::sync::atomic::Ordering;

#[test]
fn given_a_live_guard_when_its_flag_is_read_then_it_is_not_set() {
    // given
    let guard = CancelOnDrop::new();

    // when
    let cancelled = guard.flag().load(Ordering::Relaxed);

    // then
    assert!(!cancelled);
}

#[test]
fn given_a_guard_when_it_is_dropped_then_its_flag_is_set() {
    // given
    let guard = CancelOnDrop::new();
    let flag = guard.flag();

    // when
    drop(guard);

    // then
    assert!(flag.load(Ordering::Relaxed));
}

/// What axum does to a handler whose client disconnects: the future holding
/// the guard is dropped before it finishes.
#[tokio::test]
async fn given_a_task_holding_a_guard_when_the_task_is_aborted_then_the_flag_is_set() {
    // given
    let guard = CancelOnDrop::new();
    let flag = guard.flag();
    let task = tokio::spawn(async move {
        let _guard = guard;
        std::future::pending::<()>().await;
    });

    // when
    task.abort();
    let outcome = task.await;

    // then
    assert!(outcome.is_err_and(|e| e.is_cancelled()));
    assert!(flag.load(Ordering::Relaxed));
}
