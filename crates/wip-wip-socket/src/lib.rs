//! HTTP over Unix sockets and SSH channels.
//!
//! - Server side: `UnixSocketListener` lets `axum::serve` accept
//!   connections from a Unix socket (Unix targets only, so not linked here).
//! - Client side: [`HttpClient`] speaks HTTP/1.1 over any async stream,
//!   such as a local socket or a russh channel stream.
#![deny(missing_docs)]

mod error;
mod http_client;
#[cfg(unix)]
mod unix_socket_listener;

#[cfg(test)]
mod tests;

pub use crate::{
    error::{Error, Result},
    http_client::HttpClient,
};

#[cfg(unix)]
pub use crate::unix_socket_listener::UnixSocketListener;
