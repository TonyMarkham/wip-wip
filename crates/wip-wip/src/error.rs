use error_location::ErrorLocation;

use std::panic::Location;

/// Errors raised by the client.
#[derive(Debug, thiserror::Error)]
pub(crate) enum Error {
    #[error("{message} {location}")]
    Argument {
        message: String,
        location: ErrorLocation,
    },

    #[error("{message} {location}")]
    Config {
        message: String,
        location: ErrorLocation,
    },

    #[error("{message} {location}")]
    Runtime {
        message: String,
        location: ErrorLocation,
    },

    #[error("{message} {location}")]
    Ssh {
        message: String,
        location: ErrorLocation,
    },

    #[error("{message} {location}")]
    Remote {
        message: String,
        location: ErrorLocation,
    },

    #[error("{message} {location}")]
    Upload {
        message: String,
        location: ErrorLocation,
    },

    #[error("{message} {location}")]
    Health {
        message: String,
        location: ErrorLocation,
    },
}

pub(crate) type Result<T> = std::result::Result<T, Error>;

impl Error {
    #[track_caller]
    pub(crate) fn argument(message: impl Into<String>) -> Self {
        Self::Argument {
            message: message.into(),
            location: ErrorLocation::from(Location::caller()),
        }
    }

    #[track_caller]
    pub(crate) fn config(message: impl Into<String>) -> Self {
        Self::Config {
            message: message.into(),
            location: ErrorLocation::from(Location::caller()),
        }
    }

    #[track_caller]
    pub(crate) fn runtime(message: impl Into<String>) -> Self {
        Self::Runtime {
            message: message.into(),
            location: ErrorLocation::from(Location::caller()),
        }
    }

    #[track_caller]
    pub(crate) fn ssh(message: impl Into<String>) -> Self {
        Self::Ssh {
            message: message.into(),
            location: ErrorLocation::from(Location::caller()),
        }
    }

    #[track_caller]
    pub(crate) fn remote(message: impl Into<String>) -> Self {
        Self::Remote {
            message: message.into(),
            location: ErrorLocation::from(Location::caller()),
        }
    }

    #[track_caller]
    pub(crate) fn upload(message: impl Into<String>) -> Self {
        Self::Upload {
            message: message.into(),
            location: ErrorLocation::from(Location::caller()),
        }
    }

    #[track_caller]
    pub(crate) fn health(message: impl Into<String>) -> Self {
        Self::Health {
            message: message.into(),
            location: ErrorLocation::from(Location::caller()),
        }
    }
}
