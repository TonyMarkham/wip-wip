use crate::{GitError, remote::RemoteAccess};

use common::RepoUrl;

use std::sync::atomic::AtomicBool;

const URL: &str = "https://github.com/TonyMarkham/wip-wip.git";

#[test]
fn given_no_cancel_and_no_sign_in_trouble_when_a_call_fails_then_it_is_not_stopped()
-> Result<(), Box<dyn std::error::Error>> {
    // given
    let url: RepoUrl = URL.parse()?;
    let cancelled = AtomicBool::new(false);
    let access = RemoteAccess::new(&url, None, &cancelled);

    // when
    let stopped = access.stopped::<()>();

    // then
    assert!(stopped.is_none());
    Ok(())
}

#[test]
fn given_a_set_flag_when_a_call_fails_then_it_stopped_as_cancelled()
-> Result<(), Box<dyn std::error::Error>> {
    // given
    let url: RepoUrl = URL.parse()?;
    let cancelled = AtomicBool::new(true);
    let access = RemoteAccess::new(&url, None, &cancelled);

    // when
    let stopped = access.stopped::<()>();

    // then
    assert!(matches!(stopped, Some(Err(GitError::Cancelled { .. }))));
    Ok(())
}

#[test]
fn given_a_set_flag_when_checked_before_starting_then_it_is_cancelled()
-> Result<(), Box<dyn std::error::Error>> {
    // given
    let url: RepoUrl = URL.parse()?;
    let cancelled = AtomicBool::new(true);
    let access = RemoteAccess::new(&url, None, &cancelled);

    // when
    let checked = access.check_cancelled();

    // then
    assert!(matches!(checked, Err(GitError::Cancelled { .. })));
    Ok(())
}

#[test]
fn given_no_cancel_when_checked_before_starting_then_it_goes_ahead()
-> Result<(), Box<dyn std::error::Error>> {
    // given
    let url: RepoUrl = URL.parse()?;
    let cancelled = AtomicBool::new(false);
    let access = RemoteAccess::new(&url, None, &cancelled);

    // when
    let checked = access.check_cancelled();

    // then
    assert!(checked.is_ok());
    Ok(())
}
