use error_location::ErrorLocation;

use std::panic::Location;

/// Errors raised by the server.
#[derive(Debug, thiserror::Error)]
pub(crate) enum Error {
    #[error("{message} {location}")]
    Runtime {
        message: String,
        location: ErrorLocation,
    },

    #[error("{message} {location}")]
    PidFile {
        message: String,
        location: ErrorLocation,
    },

    #[error("{message} {location}")]
    Socket {
        message: String,
        location: ErrorLocation,
    },

    #[error("{message} {location}")]
    Signal {
        message: String,
        location: ErrorLocation,
    },

    #[error("{message} {location}")]
    Serve {
        message: String,
        location: ErrorLocation,
    },
}

pub(crate) type Result<T> = std::result::Result<T, Error>;

impl Error {
    #[track_caller]
    pub(crate) fn runtime(message: impl Into<String>) -> Self {
        Self::Runtime {
            message: message.into(),
            location: ErrorLocation::from(Location::caller()),
        }
    }

    #[track_caller]
    pub(crate) fn pid_file(message: impl Into<String>) -> Self {
        Self::PidFile {
            message: message.into(),
            location: ErrorLocation::from(Location::caller()),
        }
    }

    #[track_caller]
    pub(crate) fn socket(message: impl Into<String>) -> Self {
        Self::Socket {
            message: message.into(),
            location: ErrorLocation::from(Location::caller()),
        }
    }

    #[track_caller]
    pub(crate) fn signal(message: impl Into<String>) -> Self {
        Self::Signal {
            message: message.into(),
            location: ErrorLocation::from(Location::caller()),
        }
    }

    #[track_caller]
    pub(crate) fn serve(message: impl Into<String>) -> Self {
        Self::Serve {
            message: message.into(),
            location: ErrorLocation::from(Location::caller()),
        }
    }
}
