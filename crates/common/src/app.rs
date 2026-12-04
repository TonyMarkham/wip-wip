/// Names the state folder, and on Windows the start of the pipe name.
pub(crate) const APP_NAME: &str = "wip-wip";

/// Folder under your home folder that holds per-app state.
pub(crate) const LOCAL_DIRECTORY: &str = ".local";

/// File name of the server binary, without the platform's extension. The
/// client starts it from its own folder. Must match the `[[bin]]` name in
/// `crates/server/Cargo.toml`.
pub const SERVER_BINARY: &str = "wip-wip-server";
