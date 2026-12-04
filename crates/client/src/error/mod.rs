pub(crate) mod result;

use error_location::ErrorLocation;
use std::panic::Location;

/// Errors raised by the client. Each records where it was raised.
#[derive(Debug, thiserror::Error)]
pub(crate) enum Error {
    /// The tokio runtime could not be started.
    #[error("{message} {location}")]
    Runtime {
        message: String,
        location: ErrorLocation,
    },
    /// No connection to the server could be made.
    #[error("{message} {location}")]
    Connect {
        message: String,
        location: ErrorLocation,
    },
    /// The server could not be started.
    #[error("{message} {location}")]
    Spawn {
        message: String,
        location: ErrorLocation,
    },
    /// A request could not be built or sent.
    #[error("{message} {location}")]
    Request {
        message: String,
        location: ErrorLocation,
    },
    /// A reply was not the protobuf message it should be.
    #[error("{message} {location}")]
    Decode {
        message: String,
        location: ErrorLocation,
    },
    /// The server answered with an error.
    #[error("{message} {location}")]
    Server {
        message: String,
        location: ErrorLocation,
    },
    /// The result could not be written out.
    #[error("{message} {location}")]
    Output {
        message: String,
        location: ErrorLocation,
    },
    /// The remote needs credentials this client can't supply.
    #[error("{message} {location}")]
    Credentials {
        message: String,
        location: ErrorLocation,
    },
    /// The terminal could not be asked for a login.
    #[error("{message} {location}")]
    Prompt {
        message: String,
        location: ErrorLocation,
    },
}

impl Error {
    #[track_caller]
    pub(crate) fn runtime(message: impl Into<String>) -> Self {
        Self::Runtime {
            message: message.into(),
            location: ErrorLocation::from(Location::caller()),
        }
    }

    #[track_caller]
    pub(crate) fn connect(message: impl Into<String>) -> Self {
        Self::Connect {
            message: message.into(),
            location: ErrorLocation::from(Location::caller()),
        }
    }

    #[track_caller]
    pub(crate) fn spawn(message: impl Into<String>) -> Self {
        Self::Spawn {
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
    pub(crate) fn decode(message: impl Into<String>) -> Self {
        Self::Decode {
            message: message.into(),
            location: ErrorLocation::from(Location::caller()),
        }
    }

    #[track_caller]
    pub(crate) fn server(message: impl Into<String>) -> Self {
        Self::Server {
            message: message.into(),
            location: ErrorLocation::from(Location::caller()),
        }
    }

    #[track_caller]
    pub(crate) fn output(message: impl Into<String>) -> Self {
        Self::Output {
            message: message.into(),
            location: ErrorLocation::from(Location::caller()),
        }
    }

    #[track_caller]
    pub(crate) fn credentials(message: impl Into<String>) -> Self {
        Self::Credentials {
            message: message.into(),
            location: ErrorLocation::from(Location::caller()),
        }
    }

    #[track_caller]
    pub(crate) fn prompt(message: impl Into<String>) -> Self {
        Self::Prompt {
            message: message.into(),
            location: ErrorLocation::from(Location::caller()),
        }
    }
}
