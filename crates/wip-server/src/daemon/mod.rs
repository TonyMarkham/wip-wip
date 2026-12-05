//! The server process and how the proxy reaches it: the socket and log paths, starting the server
//! when it is not running, accepting connections and answering requests.

pub(crate) mod connection;
pub(crate) mod launcher;
pub(crate) mod server;
pub(crate) mod server_paths;

// ---------------------------------------------------------------------------------------------- //

pub(crate) use crate::daemon::{
    connection::Connection, launcher::Launcher, server::Server, server_paths::ServerPaths,
};
