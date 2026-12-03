#[cfg(windows)]
mod windows;
#[cfg(windows)]
pub use windows::{bind_listener, socket_name, spawn_detached, state_dir};

#[cfg(unix)]
mod unix;
#[cfg(unix)]
pub use unix::{bind_listener, socket_name, spawn_detached, state_dir};

#[cfg(not(any(windows, unix)))]
compile_error!("wip-wip supports Windows and Unix only");
