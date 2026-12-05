use crate::config::Config;

use std::path::{Path, PathBuf};

const PATH: &str = "wip-wip.toml";

#[test]
fn given_full_config_when_parsed_then_fields_are_read() {
    // given
    let text = r#"
        [wsl]
        user = "tony"
        key = 'C:\Users\tony\.ssh\wip-wip'
        port = 2222

        [server]
        binary = 'target\x86_64-unknown-linux-musl\release\wip-wip-server'
    "#;

    // when
    let config = Config::from_toml(text, Path::new(PATH)).unwrap();

    // then
    assert_eq!(config.wsl.user, "tony");
    assert_eq!(config.wsl.key, PathBuf::from(r"C:\Users\tony\.ssh\wip-wip"));
    assert_eq!(config.wsl.port.get(), 2222);
    assert_eq!(
        config.server.binary,
        PathBuf::from(r"target\x86_64-unknown-linux-musl\release\wip-wip-server")
    );
}

#[test]
fn given_port_zero_when_parsed_then_fails() {
    // given
    let text = r#"
        [wsl]
        user = "tony"
        key = "key"
        port = 0

        [server]
        binary = "server"
    "#;

    // when
    let result = Config::from_toml(text, Path::new(PATH));

    // then
    assert!(result.is_err());
}

#[test]
fn given_unknown_key_when_parsed_then_fails() {
    // given
    let text = r#"
        [wsl]
        user = "tony"
        key = "key"
        port = 2222
        host = "elsewhere"

        [server]
        binary = "server"
    "#;

    // when
    let result = Config::from_toml(text, Path::new(PATH));

    // then
    assert!(result.is_err());
}

#[test]
fn given_missing_file_when_loaded_then_error_names_path() {
    // given
    let path = Path::new("does-not-exist/wip-wip.toml");

    // when
    let error = Config::load(path).unwrap_err();

    // then
    assert!(error.to_string().contains("does-not-exist"));
}
