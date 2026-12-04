//! What the wip-wip client and server share: where the server's files
//! live, the local socket they talk over, how the client starts the server,
//! the HTTP routes, and the validated repository URL with the transport it
//! is reached over.

#![deny(missing_docs)]

mod app;
mod error;
mod repo_url;
mod routes;
mod transport;

#[cfg(windows)]
mod windows;
#[cfg(windows)]
pub use crate::windows::{bind_listener, socket_name, spawn_detached, state_dir};

#[cfg(unix)]
mod unix;
#[cfg(unix)]
pub use crate::unix::{bind_listener, socket_name, spawn_detached, state_dir};

#[cfg(not(any(windows, unix)))]
compile_error!("wip-wip supports Windows and Unix only");

#[cfg(test)]
mod tests;

pub use crate::{
    app::SERVER_BINARY,
    error::{Error as CommonError, result::Result as CommonResult},
    repo_url::RepoUrl,
    routes::{FETCH_PATH, GET_BRANCHES_PATH, HEALTH_PATH, PROTOBUF_CONTENT_TYPE},
    transport::Transport,
};
