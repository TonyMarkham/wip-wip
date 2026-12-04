use crate::{
    FetchSummary, GitError, ObjectId, RefChange, RemoteOutcome, Repo,
    tests::repo_pair::{ORIGIN_MAIN, RepoPair},
};

use std::{error::Error, sync::atomic::AtomicBool};

/// Fetches `origin` into `pair`'s local repository, expecting it to finish.
fn fetch_origin(pair: &RepoPair) -> Result<FetchSummary, Box<dyn Error>> {
    let repo = Repo::open(&pair.local_path()?)?;
    match repo.remote(&RepoPair::origin()?)?.fetch()? {
        RemoteOutcome::Done(summary) => Ok(summary),
        RemoteOutcome::CredentialsNeeded(needed) => {
            Err(format!("a local remote asked for credentials: {needed:?}").into())
        }
    }
}

#[test]
fn given_an_upstream_commit_when_fetched_then_the_remote_tracking_branch_is_created_at_it()
-> Result<(), Box<dyn Error>> {
    // given
    let pair = RepoPair::new()?;
    let commit = pair.commit_upstream("first")?;

    // when
    let summary = fetch_origin(&pair)?;

    // then
    let updates: Vec<(&str, RefChange)> = summary
        .updates
        .iter()
        .map(|update| (update.name.as_str(), update.change))
        .collect();
    assert_eq!(
        updates,
        [(
            ORIGIN_MAIN,
            RefChange::Created {
                new: commit.to_string().parse()?
            }
        )]
    );
    Ok(())
}

#[test]
fn given_a_repo_already_fetched_when_fetched_again_then_nothing_changes()
-> Result<(), Box<dyn Error>> {
    // given
    let pair = RepoPair::new()?;
    pair.commit_upstream("first")?;
    fetch_origin(&pair)?;

    // when
    let summary = fetch_origin(&pair)?;

    // then
    assert_eq!(summary, FetchSummary::default());
    Ok(())
}

#[test]
fn given_a_new_upstream_commit_since_the_last_fetch_when_fetched_then_the_branch_moved_to_it()
-> Result<(), Box<dyn Error>> {
    // given
    let pair = RepoPair::new()?;
    let first: ObjectId = pair.commit_upstream("first")?.to_string().parse()?;
    fetch_origin(&pair)?;
    let second: ObjectId = pair.commit_upstream("second")?.to_string().parse()?;

    // when
    let summary = fetch_origin(&pair)?;

    // then
    let changes: Vec<RefChange> = summary.updates.iter().map(|update| update.change).collect();
    assert_eq!(
        changes,
        [RefChange::Moved {
            old: first,
            new: second
        }]
    );
    Ok(())
}

#[test]
fn given_a_set_cancel_flag_when_fetched_then_it_is_cancelled_and_nothing_is_fetched()
-> Result<(), Box<dyn Error>> {
    // given
    let pair = RepoPair::new()?;
    pair.commit_upstream("first")?;
    let repo = Repo::open(&pair.local_path()?)?;
    let cancelled = AtomicBool::new(true);

    // when
    let outcome = repo
        .remote(&RepoPair::origin()?)?
        .cancelled_by(&cancelled)
        .fetch();

    // then
    assert!(matches!(outcome, Err(GitError::Cancelled { .. })));
    assert!(
        fetch_origin(&pair)?.updates.len() == 1,
        "the cancelled fetch fetched"
    );
    Ok(())
}

#[test]
fn given_a_remote_name_the_repo_lacks_when_asked_for_then_it_is_not_found()
-> Result<(), Box<dyn Error>> {
    // given
    let pair = RepoPair::new()?;
    let repo = Repo::open(&pair.local_path()?)?;

    // when
    let remote = repo.remote(&"upstream".parse()?);

    // then
    assert!(matches!(remote, Err(GitError::FindRemote { .. })));
    Ok(())
}

#[test]
fn given_a_folder_without_a_repo_when_opened_then_it_fails() -> Result<(), Box<dyn Error>> {
    // given
    let folder = tempfile::TempDir::new()?;
    let path = folder
        .path()
        .to_str()
        .ok_or("temporary path isn't UTF-8")?
        .parse()?;

    // when
    let repo = Repo::open(&path);

    // then
    assert!(matches!(repo, Err(GitError::OpenRepo { .. })));
    Ok(())
}
