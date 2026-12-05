//! The Windows side of reaching a WSL distro. Everything that goes through `wsl.exe` lives here.
//!
//! - [`InstalledDistros`] lists the installed distros, decoding the UTF-16 output of
//!   `wsl.exe --list`.
//! - [`Distro`] runs commands in a distro, copies a file from Windows into it, and spawns the
//!   server's `proxy` subcommand.
//! - [`ProxyStream`] is that proxy's stdin and stdout, exposed as one byte stream. The client
//!   reaches the server only through it; no TCP port is opened.
#![deny(missing_docs)]

mod distro;
mod distro_name;
mod error;
mod installed_distros;
mod proxy_stream;
mod wsl_command;

// ---------------------------------------------------------------------------------------------- //

pub use crate::{
    distro::Distro,
    distro_name::DistroName,
    error::{Error as WipTransportError, result::Result as WipTransportResult},
    installed_distros::InstalledDistros,
    proxy_stream::ProxyStream,
};
