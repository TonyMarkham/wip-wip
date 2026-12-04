//! Unix backend (Linux and macOS): a Unix domain socket inside a folder
//! only you can enter, and a server process in its own session.

mod process;
mod socket;
mod state_dir;

pub use crate::unix::{
    process::spawn_detached,
    socket::{bind_listener, socket_name},
    state_dir::state_dir,
};
