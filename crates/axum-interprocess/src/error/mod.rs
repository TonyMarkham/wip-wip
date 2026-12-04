pub(crate) mod result;

use error_location::ErrorLocation;
use std::panic::Location;

/// Errors raised by this crate. Each records where it was raised.
#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub enum Error {
    /// HTTP/1.1 could not be started on the local socket stream.
    #[error("{message} {location}")]
    Handshake {
        /// What failed.
        message: String,
        /// Where the error was raised.
        location: ErrorLocation,
    },
    /// A request could not be sent, or no response came back.
    #[error("{message} {location}")]
    Send {
        /// What failed.
        message: String,
        /// Where the error was raised.
        location: ErrorLocation,
    },
    /// The response body could not be read.
    #[error("{message} {location}")]
    ReadBody {
        /// What failed.
        message: String,
        /// Where the error was raised.
        location: ErrorLocation,
    },
}

impl Error {
    #[track_caller]
    pub(crate) fn handshake(message: impl Into<String>) -> Self {
        Self::Handshake {
            message: message.into(),
            location: ErrorLocation::from(Location::caller()),
        }
    }

    #[track_caller]
    pub(crate) fn send(message: impl Into<String>) -> Self {
        Self::Send {
            message: message.into(),
            location: ErrorLocation::from(Location::caller()),
        }
    }

    #[track_caller]
    pub(crate) fn read_body(message: impl Into<String>) -> Self {
        Self::ReadBody {
            message: message.into(),
            location: ErrorLocation::from(Location::caller()),
        }
    }
}
