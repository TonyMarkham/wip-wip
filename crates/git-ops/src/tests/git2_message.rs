use crate::error::Git2Message;

use git2::{ErrorClass, ErrorCode};

#[test]
fn given_a_message_ending_in_a_newline_when_shown_then_it_stays_on_one_line_with_class_and_code() {
    // given
    let error = git2::Error::new(ErrorCode::Auth, ErrorClass::Ssh, "authentication failed\n");

    // when
    let shown = Git2Message(&error).to_string();

    // then
    assert_eq!(shown, "authentication failed (class Ssh, code Auth)");
}
