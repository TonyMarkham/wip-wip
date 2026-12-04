use crate::Login;

/// Stands in for a real token, so a leak is easy to spot.
const PASSWORD: &str = "ghp_not-a-real-token";

#[test]
fn given_a_login_when_debug_printed_then_the_password_is_left_out() {
    // given
    let login = Login::new("TonyMarkham", PASSWORD);

    // when
    let printed = format!("{login:?}");

    // then
    assert!(printed.contains("TonyMarkham"));
    assert!(!printed.contains(PASSWORD));
}
