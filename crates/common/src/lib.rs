#[cfg(not(windows))]
compile_error!("wip-wip is Windows-only for now; Unix support is the next step");

mod windows;
pub use windows::{bind_listener, socket_name, spawn_detached, state_dir};
