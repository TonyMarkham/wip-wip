use crate::{BranchName, GitError};

const NESTED_NAME: &str = "feature/server-client";

#[test]
fn given_a_nested_name_when_parsed_then_it_is_kept_as_written() -> Result<(), GitError> {
    // given
    let text = NESTED_NAME;

    // when
    let name: BranchName = text.parse()?;

    // then
    assert_eq!(name.as_str(), NESTED_NAME);
    Ok(())
}

#[test]
fn given_names_git_refuses_when_parsed_then_each_is_refused() {
    // given
    let refused = [
        "HEAD",
        "-leading-dash",
        "two..dots",
        "ends.lock",
        "has space",
        "",
    ];

    for text in refused {
        // when
        let parsed = text.parse::<BranchName>();

        // then
        assert!(
            matches!(parsed, Err(GitError::InvalidBranchName { .. })),
            "{text:?} was accepted"
        );
    }
}

#[test]
fn given_a_branch_ref_when_read_as_a_branch_then_it_is_the_name_without_the_prefix()
-> Result<(), Box<dyn std::error::Error>> {
    // given
    let ref_name = "refs/heads/feature/server-client";

    // when
    let name =
        BranchName::from_ref_name(ref_name).ok_or("a branch ref was not read as a branch")??;

    // then
    assert_eq!(name.as_str(), NESTED_NAME);
    Ok(())
}

#[test]
fn given_refs_that_are_not_branches_when_read_as_a_branch_then_none_is() {
    // given
    let not_branches = ["refs/tags/v1.0", "refs/remotes/origin/main", "HEAD"];

    for ref_name in not_branches {
        // when
        let name = BranchName::from_ref_name(ref_name);

        // then
        assert!(name.is_none(), "{ref_name} was read as a branch");
    }
}

#[test]
fn given_a_branch_ref_with_an_invalid_name_when_read_as_a_branch_then_it_is_refused() {
    // given
    let ref_name = "refs/heads/two..dots";

    // when
    let name = BranchName::from_ref_name(ref_name);

    // then
    assert!(matches!(
        name,
        Some(Err(GitError::InvalidBranchName { .. }))
    ));
}
