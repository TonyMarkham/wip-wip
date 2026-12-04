//! Windows backend: a named pipe that only you and SYSTEM can open, and a
//! server process that outlives the terminal that started it.

mod process;
mod socket;
mod state_dir;

pub use crate::windows::{
    process::spawn_detached,
    socket::{bind_listener, socket_name},
    state_dir::state_dir,
};
