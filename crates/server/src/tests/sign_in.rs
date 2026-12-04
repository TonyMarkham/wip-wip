use crate::sign_in::SignIn;

use common::Transport;
use proto::{CredentialsReason, Login};

use git2::{CredentialType, ErrorCode};
use std::sync::atomic::AtomicBool;

const URL: &str = "https://github.com/TonyMarkham/wip-wip.git";

fn login() -> Login {
    Login {
        username: "TonyMarkham".to_owned(),
        password: "ghp_not-a-real-token".to_owned(),
    }
}

#[test]
fn given_a_sent_login_when_https_asks_once_then_it_is_offered_and_nothing_is_needed() {
    // given
    let login = login();
    let cancelled = AtomicBool::new(false);
    let sign_in = SignIn::new(Transport::Https, Some(&login), &cancelled);

    // when
    let answer = sign_in.answer(URL, None, CredentialType::USER_PASS_PLAINTEXT);

    // then
    assert!(answer.is_ok());
    assert!(sign_in.needed().is_none());
}

#[test]
fn given_a_sent_login_when_https_asks_again_then_it_gives_up_with_sent_login_refused() {
    // given
    let login = login();
    let cancelled = AtomicBool::new(false);
    let sign_in = SignIn::new(Transport::Https, Some(&login), &cancelled);
    let _offered = sign_in.answer(URL, None, CredentialType::USER_PASS_PLAINTEXT);

    // when
    let answer = sign_in.answer(URL, None, CredentialType::USER_PASS_PLAINTEXT);

    // then
    assert!(matches!(&answer, Err(e) if e.code() == ErrorCode::Auth));
    let needed = sign_in.needed();
    assert_eq!(
        needed.map(|needed| needed.reason()),
        Some(CredentialsReason::SentLoginRefused)
    );
}

#[test]
fn given_an_https_remote_asking_for_an_ssh_key_when_answered_then_it_fails_without_needing_credentials()
 {
    // given
    let login = login();
    let cancelled = AtomicBool::new(false);
    let sign_in = SignIn::new(Transport::Https, Some(&login), &cancelled);

    // when
    let answer = sign_in.answer(URL, None, CredentialType::SSH_KEY);

    // then
    assert!(answer.is_err());
    assert!(sign_in.needed().is_none());
}

#[test]
fn given_an_ssh_remote_asking_for_a_password_when_answered_then_it_fails_without_needing_credentials()
 {
    // given
    let cancelled = AtomicBool::new(false);
    let sign_in = SignIn::new(Transport::Ssh, None, &cancelled);

    // when
    let answer = sign_in.answer(URL, Some("git"), CredentialType::USER_PASS_PLAINTEXT);

    // then
    assert!(answer.is_err());
    assert!(sign_in.needed().is_none());
}

#[test]
fn given_a_cancelled_request_when_asked_then_it_stops_without_needing_credentials() {
    // given
    let login = login();
    let cancelled = AtomicBool::new(true);
    let sign_in = SignIn::new(Transport::Https, Some(&login), &cancelled);

    // when
    let answer = sign_in.answer(URL, None, CredentialType::USER_PASS_PLAINTEXT);

    // then
    assert!(answer.is_err());
    assert!(sign_in.needed().is_none());
}
