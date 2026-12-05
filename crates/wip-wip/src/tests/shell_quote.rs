use crate::server_manager::shell_quote;

#[test]
fn given_plain_path_when_quoted_then_wrapped_in_single_quotes() {
    // given
    let path = "/home/tony/.local/share/wip-wip";

    // when
    let quoted = shell_quote(path);

    // then
    assert_eq!(quoted, "'/home/tony/.local/share/wip-wip'");
}

#[test]
fn given_single_quote_when_quoted_then_escaped() {
    // given
    let path = "/home/o'brien";

    // when
    let quoted = shell_quote(path);

    // then
    assert_eq!(quoted, r"'/home/o'\''brien'");
}
