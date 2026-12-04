use crate::{GitError, RefChange, RefName, RemoteName, RepoPath};

use git2::Oid;

const COMMIT: &str = "d631f1c4890df0bffaa476b95bfb2fa183210ce7";

#[test]
fn given_full_ref_names_when_parsed_then_they_are_kept() -> Result<(), GitError> {
    // given
    let names = [
        "refs/heads/main",
        "refs/remotes/origin/main",
        "refs/tags/v1.0",
    ];

    for text in names {
        // when
        let name: RefName = text.parse()?;

        // then
        assert_eq!(name.as_str(), text);
    }
    Ok(())
}

#[test]
fn given_ref_names_git_refuses_when_parsed_then_each_is_refused() {
    // given
    let refused = [
        "refs/heads/two..dots",
        "refs/heads/ends.lock",
        "refs/heads/",
        "",
    ];

    for text in refused {
        // when
        let parsed = text.parse::<RefName>();

        // then
        assert!(
            matches!(parsed, Err(GitError::InvalidRefName { .. })),
            "{text:?} was accepted"
        );
    }
}

#[test]
fn given_remote_names_when_parsed_then_valid_ones_are_kept_and_others_refused() {
    // given
    let accepted = ["origin", "upstream", "my-fork"];
    let refused = ["", "two..dots", "has space"];

    // when
    let parsed_accepted = accepted.map(|text| text.parse::<RemoteName>().is_ok());
    let parsed_refused = refused.map(|text| {
        matches!(
            text.parse::<RemoteName>(),
            Err(GitError::InvalidRemoteName { .. })
        )
    });

    // then
    assert_eq!(parsed_accepted, [true; 3]);
    assert_eq!(parsed_refused, [true; 3]);
}

#[test]
fn given_a_relative_path_when_parsed_as_a_repo_path_then_it_is_refused() {
    // given
    let text = "repos/wip-wip";

    // when
    let parsed = text.parse::<RepoPath>();

    // then
    assert!(matches!(parsed, Err(GitError::InvalidRepoPath { .. })));
}

#[test]
fn given_libgit2_id_pairs_when_read_as_changes_then_zero_means_no_object()
-> Result<(), Box<dyn std::error::Error>> {
    // given
    let commit = Oid::from_str(COMMIT)?;
    let zero = Oid::ZERO_SHA1;
    let id = COMMIT.parse()?;

    // when
    let created = RefChange::from_oids(zero, commit);
    let moved = RefChange::from_oids(commit, commit);
    let deleted = RefChange::from_oids(commit, zero);
    let neither = RefChange::from_oids(zero, zero);

    // then
    assert_eq!(created, Some(RefChange::Created { new: id }));
    assert_eq!(moved, Some(RefChange::Moved { old: id, new: id }));
    assert_eq!(deleted, Some(RefChange::Deleted { old: id }));
    assert_eq!(neither, None);
    Ok(())
}
