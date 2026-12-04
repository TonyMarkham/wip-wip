use crate::sign_in_problem::SignInProblem;

use common::{CommonResult, RepoUrl};
use proto::{CredentialsNeeded, CredentialsReason};

use std::path::Path;

const HTTPS_URL: &str = "https://github.com/TonyMarkham/wip-wip.git";
const SSH_URL: &str = "git@github.com:TonyMarkham/wip-wip.git";
const SERVER_AGENT: &str = "/tmp/ssh-server/agent.1";
const SHELL_AGENT: &str = "/tmp/ssh-shell/agent.2";

fn needed(reason: CredentialsReason, ssh_agent: Option<&str>) -> CredentialsNeeded {
    CredentialsNeeded {
        reason: reason.into(),
        ssh_agent: ssh_agent.map(str::to_owned),
    }
}

#[test]
fn given_an_https_reason_when_checked_then_a_login_is_wanted() -> CommonResult<()> {
    // given
    let url: RepoUrl = HTTPS_URL.parse()?;
    let reasons = [
        CredentialsReason::NoLogin,
        CredentialsReason::SentLoginRefused,
        CredentialsReason::SavedLoginRefused,
    ];

    // when
    let wanted =
        reasons.map(|reason| SignInProblem::new(&url, needed(reason, None), None).wants_login());

    // then
    assert_eq!(wanted, [true; 3]);
    Ok(())
}

#[test]
fn given_an_ssh_reason_when_checked_then_no_login_is_wanted() -> CommonResult<()> {
    // given
    let url: RepoUrl = SSH_URL.parse()?;
    let reasons = [
        CredentialsReason::NoSshAgent,
        CredentialsReason::SshAgentEmpty,
        CredentialsReason::SshKeysRefused,
        CredentialsReason::SshAgentUnreadable,
        CredentialsReason::Unspecified,
    ];

    // when
    let wanted = reasons.map(|reason| {
        SignInProblem::new(&url, needed(reason, Some(SERVER_AGENT)), None).wants_login()
    });

    // then
    assert_eq!(wanted, [false; 5]);
    Ok(())
}

#[test]
fn given_a_server_without_the_shells_agent_when_explained_then_it_says_to_restart_the_server()
-> CommonResult<()> {
    // given
    let url: RepoUrl = SSH_URL.parse()?;
    let problem = SignInProblem::new(
        &url,
        needed(CredentialsReason::NoSshAgent, None),
        Some(Path::new(SHELL_AGENT)),
    );

    // when
    let explained = problem.to_string();

    // then
    assert!(explained.contains("started before it"));
    assert!(explained.contains("ssh-shell"));
    Ok(())
}

#[test]
fn given_no_agent_anywhere_when_explained_then_it_says_to_start_one() -> CommonResult<()> {
    // given
    let url: RepoUrl = SSH_URL.parse()?;
    let problem = SignInProblem::new(
        &url,
        needed(CredentialsReason::NoSshAgent, Some(SERVER_AGENT)),
        Some(Path::new(SERVER_AGENT)),
    );

    // when
    let explained = problem.to_string();

    // then
    assert!(explained.contains("start one and load your key with ssh-add"));
    assert!(!explained.contains("started before it"));
    Ok(())
}

#[test]
fn given_an_empty_agent_when_explained_then_it_names_the_agent_and_ssh_add() -> CommonResult<()> {
    // given
    let url: RepoUrl = SSH_URL.parse()?;
    let problem = SignInProblem::new(
        &url,
        needed(CredentialsReason::SshAgentEmpty, Some(SERVER_AGENT)),
        None,
    );

    // when
    let explained = problem.to_string();

    // then
    assert!(explained.contains(SERVER_AGENT));
    assert!(explained.contains("ssh-add"));
    Ok(())
}
