pub(crate) mod result;

use error_location::ErrorLocation;
use std::panic::Location;

/// Errors raised by this crate. Each records where it was raised.
#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub enum Error {
    /// The state folder could not be found or created.
    #[error("{message} {location}")]
    StateDir {
        /// What failed.
        message: String,
        /// Where the error was raised.
        location: ErrorLocation,
    },
    /// The local socket name could not be built.
    #[error("{message} {location}")]
    SocketName {
        /// What failed.
        message: String,
        /// Where the error was raised.
        location: ErrorLocation,
    },
    /// The local socket listener could not be created.
    #[error("{message} {location}")]
    Bind {
        /// What failed.
        message: String,
        /// Where the error was raised.
        location: ErrorLocation,
    },
    /// The server process could not be started.
    #[error("{message} {location}")]
    Spawn {
        /// What failed.
        message: String,
        /// Where the error was raised.
        location: ErrorLocation,
    },
    /// A string is not a repository URL wip-wip can reach.
    #[error("{message} {location}")]
    InvalidRepoUrl {
        /// What failed.
        message: String,
        /// Where the error was raised.
        location: ErrorLocation,
    },
}

impl Error {
    #[track_caller]
    pub(crate) fn state_dir(message: impl Into<String>) -> Self {
        Self::StateDir {
            message: message.into(),
            location: ErrorLocation::from(Location::caller()),
        }
    }

    #[track_caller]
    pub(crate) fn socket_name(message: impl Into<String>) -> Self {
        Self::SocketName {
            message: message.into(),
            location: ErrorLocation::from(Location::caller()),
        }
    }

    #[track_caller]
    pub(crate) fn bind(message: impl Into<String>) -> Self {
        Self::Bind {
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
    pub(crate) fn invalid_repo_url(message: impl Into<String>) -> Self {
        Self::InvalidRepoUrl {
            message: message.into(),
            location: ErrorLocation::from(Location::caller()),
        }
    }
}
