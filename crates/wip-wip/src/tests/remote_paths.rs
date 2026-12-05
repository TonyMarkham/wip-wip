use crate::remote_paths::RemotePaths;

#[test]
fn given_home_with_newline_when_resolved_then_paths_are_under_it() {
    // given
    let home = "/home/tony/\n";

    // when
    let paths = RemotePaths::under_home(home).unwrap();

    // then
    assert_eq!(paths.dir, "/home/tony/.local/share/wip-wip");
    assert_eq!(
        paths.binary,
        "/home/tony/.local/share/wip-wip/wip-wip-server"
    );
    assert_eq!(paths.socket, "/home/tony/.local/share/wip-wip/server.sock");
    assert_eq!(paths.pid_file, "/home/tony/.local/share/wip-wip/server.pid");
    assert_eq!(paths.log_file, "/home/tony/.local/share/wip-wip/server.log");
}

#[test]
fn given_relative_home_when_resolved_then_fails() {
    // given
    let home = "home/tony";

    // when
    let result = RemotePaths::under_home(home);

    // then
    assert!(result.is_err());
}
