/// The workspace root: this crate lives in `crates/wip-client`, two folders below it.
pub const WORKSPACE_ROOT: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../..");

/// The output folder of the release profile, inside the target's folder.
pub const PROFILE_DIR: &str = "release";

/// Cargo's output folder, in the workspace root.
pub const TARGET_DIR: &str = "target";
