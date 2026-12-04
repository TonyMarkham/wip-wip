use crate::{FetchRequest, GetBranchesRequest, Login};

/// Stands in for a real token, so a leak is easy to spot.
const PASSWORD: &str = "ghp_not-a-real-token";

#[test]
fn given_a_login_when_debug_printed_then_the_password_is_left_out() {
    // given
    let login = Login {
        username: "TonyMarkham".to_owned(),
        password: PASSWORD.to_owned(),
    };

    // when
    let printed = format!("{login:?}");

    // then
    assert!(printed.contains("TonyMarkham"));
    assert!(!printed.contains(PASSWORD));
}

#[test]
fn given_a_request_with_a_login_when_debug_printed_then_the_password_is_left_out() {
    // given
    let request = GetBranchesRequest {
        url: "https://github.com/TonyMarkham/wip-wip.git".to_owned(),
        login: Some(Login {
            username: "TonyMarkham".to_owned(),
            password: PASSWORD.to_owned(),
        }),
    };

    // when
    let printed = format!("{request:?}");

    // then
    assert!(!printed.contains(PASSWORD));
}

#[test]
fn given_a_fetch_request_with_a_login_when_debug_printed_then_the_password_is_left_out() {
    // given
    let request = FetchRequest {
        repo_path: "/home/tony/git/wip-wip".to_owned(),
        remote: "origin".to_owned(),
        login: Some(Login {
            username: "TonyMarkham".to_owned(),
            password: PASSWORD.to_owned(),
        }),
    };

    // when
    let printed = format!("{request:?}");

    // then
    assert!(!printed.contains(PASSWORD));
}
