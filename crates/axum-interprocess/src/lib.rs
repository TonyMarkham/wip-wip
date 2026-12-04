//! Serves an axum app over a local socket, and talks to it with hyper.
//!
//! A local socket is a named pipe on Windows and a Unix domain socket on
//! Linux and macOS. [`interprocess`] picks the right one, so the types here
//! have no platform-specific code. Nothing listens on a network port.
//!
//! - Server: wrap an `interprocess` tokio listener in a
//!   [`LocalSocketListener`] and pass it to `axum::serve`.
//! - Client: connect an `interprocess` tokio stream and start HTTP/1.1 on
//!   it with [`LocalSocketClient::handshake`].

#![deny(missing_docs)]

mod client;
mod error;
mod listener;

pub use crate::{
    client::LocalSocketClient,
    error::{Error as AxumInterprocessError, result::Result as AxumInterprocessResult},
    listener::LocalSocketListener,
};
