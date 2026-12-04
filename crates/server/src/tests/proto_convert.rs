use crate::routes::proto_convert;

use git_ops::{Branch, CredentialsNeeded, FetchSummary, RefChange, RefUpdate, RemoteOutcome};

use std::path::PathBuf;

/// Stands in for a real token, so a leak is easy to spot.
const PASSWORD: &str = "ghp_not-a-real-token";
const AGENT_PATH: &str = "/tmp/ssh-agent.sock";
const MAIN_COMMIT: &str = "1111111111111111111111111111111111111111";
const FEATURE_COMMIT: &str = "2222222222222222222222222222222222222222";

/// Every `CredentialsNeeded` case, with the wire reason and agent location
/// it must become.
fn credentials_cases() -> [(
    CredentialsNeeded,
    proto::CredentialsReason,
    Option<&'static str>,
); 8] {
    [
        (
            CredentialsNeeded::NoLogin,
            proto::CredentialsReason::NoLogin,
            None,
        ),
        (
            CredentialsNeeded::SentLoginRefused,
            proto::CredentialsReason::SentLoginRefused,
            None,
        ),
        (
            CredentialsNeeded::SavedLoginRefused,
            proto::CredentialsReason::SavedLoginRefused,
            None,
        ),
        (
            CredentialsNeeded::NoSshAgent { agent: None },
            proto::CredentialsReason::NoSshAgent,
            None,
        ),
        (
            CredentialsNeeded::NoSshAgent {
                agent: Some(PathBuf::from(AGENT_PATH)),
            },
            proto::CredentialsReason::NoSshAgent,
            Some(AGENT_PATH),
        ),
        (
            CredentialsNeeded::SshAgentEmpty {
                agent: PathBuf::from(AGENT_PATH),
            },
            proto::CredentialsReason::SshAgentEmpty,
            Some(AGENT_PATH),
        ),
        (
            CredentialsNeeded::SshKeysRefused {
                agent: PathBuf::from(AGENT_PATH),
            },
            proto::CredentialsReason::SshKeysRefused,
            Some(AGENT_PATH),
        ),
        (
            CredentialsNeeded::SshAgentUnreadable {
                agent: PathBuf::from(AGENT_PATH),
            },
            proto::CredentialsReason::SshAgentUnreadable,
            Some(AGENT_PATH),
        ),
    ]
}

#[test]
fn given_a_wire_login_when_converted_then_the_user_name_is_kept_and_debug_leaves_the_password_out()
{
    // given
    let wire = proto::Login {
        username: "TonyMarkham".to_owned(),
        password: PASSWORD.to_owned(),
    };

    // when
    let login = proto_convert::login(wire);

    // then
    assert_eq!(login.username(), "TonyMarkham");
    assert!(!format!("{login:?}").contains(PASSWORD));
}

#[test]
fn given_branches_when_converted_then_the_wire_lists_them_in_order()
-> Result<(), Box<dyn std::error::Error>> {
    // given
    let outcome = RemoteOutcome::Done(vec![
        Branch {
            name: "main".parse()?,
            commit: MAIN_COMMIT.parse()?,
        },
        Branch {
            name: "feature/server-client".parse()?,
            commit: FEATURE_COMMIT.parse()?,
        },
    ]);

    // when
    let wire = proto_convert::get_branches_outcome(outcome);

    // then
    let proto::GetBranchesOutcome::Branches(branches) = wire else {
        return Err(format!("expected branches, got {wire:?}").into());
    };
    let pairs: Vec<(&str, &str)> = branches
        .branches
        .iter()
        .map(|branch| (branch.name.as_str(), branch.commit.as_str()))
        .collect();
    assert_eq!(
        pairs,
        [
            ("main", MAIN_COMMIT),
            ("feature/server-client", FEATURE_COMMIT)
        ]
    );
    Ok(())
}

#[test]
fn given_each_credentials_case_when_converted_then_the_wire_carries_its_reason_and_agent()
-> Result<(), Box<dyn std::error::Error>> {
    for (needed, expected_reason, expected_agent) in credentials_cases() {
        // given
        let outcome = RemoteOutcome::CredentialsNeeded(needed);

        // when
        let wire = proto_convert::get_branches_outcome(outcome);

        // then
        let proto::GetBranchesOutcome::CredentialsNeeded(needed) = wire else {
            return Err(format!("expected credentials needed, got {wire:?}").into());
        };
        assert_eq!(needed.reason(), expected_reason);
        assert_eq!(needed.ssh_agent.as_deref(), expected_agent);
    }
    Ok(())
}

#[test]
fn given_each_kind_of_ref_change_when_converted_then_the_wire_has_an_id_on_the_matching_sides()
-> Result<(), Box<dyn std::error::Error>> {
    // given
    let main = MAIN_COMMIT.parse()?;
    let feature = FEATURE_COMMIT.parse()?;
    let outcome = RemoteOutcome::Done(FetchSummary {
        updates: vec![
            RefUpdate {
                name: "refs/remotes/origin/main".parse()?,
                change: RefChange::Created { new: main },
            },
            RefUpdate {
                name: "refs/remotes/origin/feature".parse()?,
                change: RefChange::Moved {
                    old: main,
                    new: feature,
                },
            },
            RefUpdate {
                name: "refs/remotes/origin/gone".parse()?,
                change: RefChange::Deleted { old: feature },
            },
        ],
    });

    // when
    let wire = proto_convert::fetch_outcome(outcome);

    // then
    let proto::FetchOutcome::Summary(summary) = wire else {
        return Err(format!("expected a summary, got {wire:?}").into());
    };
    let updates: Vec<(&str, Option<&str>, Option<&str>)> = summary
        .updates
        .iter()
        .map(|update| {
            (
                update.name.as_str(),
                update.old.as_deref(),
                update.new.as_deref(),
            )
        })
        .collect();
    assert_eq!(
        updates,
        [
            ("refs/remotes/origin/main", None, Some(MAIN_COMMIT)),
            (
                "refs/remotes/origin/feature",
                Some(MAIN_COMMIT),
                Some(FEATURE_COMMIT)
            ),
            ("refs/remotes/origin/gone", Some(FEATURE_COMMIT), None),
        ]
    );
    Ok(())
}
