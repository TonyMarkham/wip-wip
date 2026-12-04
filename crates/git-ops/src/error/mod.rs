mod git2_message;
pub(crate) mod result;

pub(crate) use crate::error::git2_message::Git2Message;

use error_location::ErrorLocation;
use std::panic::Location;

/// Errors raised by this crate. Each records where it was raised.
///
/// Not `#[non_exhaustive]`: the server matches it exhaustively to pick an
/// HTTP status, so a new variant fails to compile until the server has
/// decided on one.
#[derive(Debug, thiserror::Error)]
pub enum Error {
    /// A string is not a full object ID.
    #[error("{message} {location}")]
    InvalidObjectId {
        /// What failed.
        message: String,
        /// Where the error was raised.
        location: ErrorLocation,
    },
    /// A string is not a valid branch name.
    #[error("{message} {location}")]
    InvalidBranchName {
        /// What failed.
        message: String,
        /// Where the error was raised.
        location: ErrorLocation,
    },
    /// libgit2 refused to set up a remote for the URL.
    #[error("{message} {location}")]
    InvalidRemote {
        /// What failed.
        message: String,
        /// Where the error was raised.
        location: ErrorLocation,
    },
    /// The remote could not be reached, or refused the connection for a
    /// reason other than missing credentials.
    #[error("{message} {location}")]
    Connect {
        /// What failed.
        message: String,
        /// Where the error was raised.
        location: ErrorLocation,
    },
    /// The remote was reached, but its refs could not be read.
    #[error("{message} {location}")]
    ReadRefs {
        /// What failed.
        message: String,
        /// Where the error was raised.
        location: ErrorLocation,
    },
    /// The caller set the cancel flag, and the work stopped at its next
    /// check.
    #[error("{message} {location}")]
    Cancelled {
        /// What was stopped.
        message: String,
        /// Where the error was raised.
        location: ErrorLocation,
    },
}

impl Error {
    #[track_caller]
    pub(crate) fn invalid_object_id(message: impl Into<String>) -> Self {
        Self::InvalidObjectId {
            message: message.into(),
            location: ErrorLocation::from(Location::caller()),
        }
    }

    #[track_caller]
    pub(crate) fn invalid_branch_name(message: impl Into<String>) -> Self {
        Self::InvalidBranchName {
            message: message.into(),
            location: ErrorLocation::from(Location::caller()),
        }
    }

    #[track_caller]
    pub(crate) fn invalid_remote(message: impl Into<String>) -> Self {
        Self::InvalidRemote {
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
    pub(crate) fn read_refs(message: impl Into<String>) -> Self {
        Self::ReadRefs {
            message: message.into(),
            location: ErrorLocation::from(Location::caller()),
        }
    }

    #[track_caller]
    pub(crate) fn cancelled(message: impl Into<String>) -> Self {
        Self::Cancelled {
            message: message.into(),
            location: ErrorLocation::from(Location::caller()),
        }
    }

    /// What failed, without the location.
    #[must_use]
    pub fn message(&self) -> &str {
        match self {
            Self::InvalidObjectId { message, .. }
            | Self::InvalidBranchName { message, .. }
            | Self::InvalidRemote { message, .. }
            | Self::Connect { message, .. }
            | Self::ReadRefs { message, .. }
            | Self::Cancelled { message, .. } => message,
        }
    }

    /// Where in this crate the error was raised.
    #[must_use]
    pub fn location(&self) -> ErrorLocation {
        match self {
            Self::InvalidObjectId { location, .. }
            | Self::InvalidBranchName { location, .. }
            | Self::InvalidRemote { location, .. }
            | Self::Connect { location, .. }
            | Self::ReadRefs { location, .. }
            | Self::Cancelled { location, .. } => *location,
        }
    }
}
