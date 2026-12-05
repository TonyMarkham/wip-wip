//! The proxy that runs inside the WSL distro, between `wsl.exe` and `wip-server`.
//!
//! The Windows client talks to the server only through the stdin and stdout of a `wsl.exe` child
//! process; no TCP port is opened. Inside the distro, `Relay` copies raw bytes, without
//! interpreting them, from stdin to the server's Unix socket and from the socket to stdout.
//!
//! `wip-server` runs this as its `proxy` subcommand, so only one binary is installed into the
//! distro. The relay needs Unix sockets, so it is only built on Unix.
#![deny(missing_docs)]
// The error constructors are only called by the Unix-only relay.
#![cfg_attr(not(unix), allow(dead_code))]

mod error;
#[cfg(unix)]
mod relay;

// ---------------------------------------------------------------------------------------------- //

pub use crate::error::{Error as WipProxyError, result::Result as WipProxyResult};
#[cfg(unix)]
pub use crate::relay::Relay;
