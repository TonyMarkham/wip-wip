use crate::{GitError, remote_branches};

use common::RepoUrl;

use std::sync::atomic::AtomicBool;

/// Never contacted: the call is cancelled before it connects.
const URL: &str = "https://github.com/TonyMarkham/wip-wip.git";
/// Port 0 on the loopback address: the connection is refused at once,
/// without touching the network.
const UNREACHABLE_URL: &str = "ssh://git@127.0.0.1:0/wip-wip.git";

#[test]
fn given_work_cancelled_before_it_starts_when_branches_are_asked_for_then_it_is_cancelled_without_connecting()
-> Result<(), Box<dyn std::error::Error>> {
    // given
    let url: RepoUrl = URL.parse()?;
    let cancelled = AtomicBool::new(true);

    // when
    let outcome = remote_branches(&url, None, &cancelled);

    // then
    assert!(matches!(outcome, Err(GitError::Cancelled { .. })));
    Ok(())
}

#[test]
fn given_a_remote_nothing_listens_for_when_branches_are_asked_for_then_it_fails_to_connect()
-> Result<(), Box<dyn std::error::Error>> {
    // given
    let url: RepoUrl = UNREACHABLE_URL.parse()?;
    let cancelled = AtomicBool::new(false);

    // when
    let outcome = remote_branches(&url, None, &cancelled);

    // then
    assert!(matches!(outcome, Err(GitError::Connect { .. })));
    Ok(())
}
