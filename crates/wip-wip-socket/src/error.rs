use error_location::ErrorLocation;

use std::panic::Location;

/// Errors raised by this crate.
#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub enum Error {
    /// The HTTP/1.1 handshake over the stream failed.
    #[error("{message} {location}")]
    Handshake {
        /// What failed.
        message: String,
        /// Where the error was raised.
        location: ErrorLocation,
    },

    /// Sending a request or receiving its response head failed.
    #[error("{message} {location}")]
    Request {
        /// What failed.
        message: String,
        /// Where the error was raised.
        location: ErrorLocation,
    },

    /// Reading a response body failed.
    #[error("{message} {location}")]
    Body {
        /// What failed.
        message: String,
        /// Where the error was raised.
        location: ErrorLocation,
    },

    /// Binding a Unix socket failed.
    #[cfg(unix)]
    #[error("{message} {location}")]
    Bind {
        /// What failed.
        message: String,
        /// Where the error was raised.
        location: ErrorLocation,
    },
}

/// Result type of this crate.
pub type Result<T> = std::result::Result<T, Error>;

impl Error {
    #[track_caller]
    pub(crate) fn handshake(message: impl Into<String>) -> Self {
        Self::Handshake {
            message: message.into(),
            location: ErrorLocation::from(Location::caller()),
        }
    }

    #[track_caller]
    pub(crate) fn request(message: impl Into<String>) -> Self {
        Self::Request {
            message: message.into(),
            location: ErrorLocation::from(Location::caller()),
        }
    }

    #[track_caller]
    pub(crate) fn body(message: impl Into<String>) -> Self {
        Self::Body {
            message: message.into(),
            location: ErrorLocation::from(Location::caller()),
        }
    }

    #[cfg(unix)]
    #[track_caller]
    pub(crate) fn bind(message: impl Into<String>) -> Self {
        Self::Bind {
            message: message.into(),
            location: ErrorLocation::from(Location::caller()),
        }
    }
}
