use crate::{
    GitError, Remote, RemoteOutcome,
    tests::repo_pair::{MAIN, RepoPair},
};

use common::RepoUrl;

use std::{error::Error, sync::atomic::AtomicBool};

/// Never contacted: the call is cancelled before it connects.
const URL: &str = "https://github.com/TonyMarkham/wip-wip.git";
/// Port 0 on the loopback address: the connection is refused at once,
/// without touching the network.
const UNREACHABLE_URL: &str = "ssh://git@127.0.0.1:0/wip-wip.git";

#[test]
fn given_work_cancelled_before_it_starts_when_branches_are_asked_for_then_it_is_cancelled_without_connecting()
-> Result<(), Box<dyn Error>> {
    // given
    let url: RepoUrl = URL.parse()?;
    let cancelled = AtomicBool::new(true);

    // when
    let outcome = Remote::detached(&url).cancelled_by(&cancelled).branches();

    // then
    assert!(matches!(outcome, Err(GitError::Cancelled { .. })));
    Ok(())
}

#[test]
fn given_a_remote_nothing_listens_for_when_branches_are_asked_for_then_it_fails_to_connect()
-> Result<(), Box<dyn Error>> {
    // given
    let url: RepoUrl = UNREACHABLE_URL.parse()?;

    // when
    let outcome = Remote::detached(&url).branches();

    // then
    assert!(matches!(outcome, Err(GitError::Connect { .. })));
    Ok(())
}

#[test]
fn given_a_local_repo_with_a_commit_when_branches_are_asked_for_then_main_is_listed_at_it()
-> Result<(), Box<dyn Error>> {
    // given
    let pair = RepoPair::new()?;
    let commit = pair.commit_upstream("first")?;
    let url = pair.upstream_url()?;

    // when
    let outcome = Remote::detached(&url).branches()?;

    // then
    let RemoteOutcome::Done(branches) = outcome else {
        return Err(format!("a local remote asked for credentials: {outcome:?}").into());
    };
    let listed: Vec<(String, String)> = branches
        .iter()
        .map(|branch| (branch.name.to_string(), branch.commit.to_string()))
        .collect();
    assert_eq!(listed, [(MAIN.to_owned(), commit.to_string())]);
    Ok(())
}
