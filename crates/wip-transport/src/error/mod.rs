pub mod result;

// ---------------------------------------------------------------------------------------------- //

use error_location::ErrorLocation;

/// Every error this crate reports.
#[derive(Debug, thiserror::Error)]
pub enum Error {
    /// Starting `wsl.exe`, waiting for it or reading a local file failed.
    #[error("[Io Error]: {message} {location}")]
    Io {
        /// What failed, followed by the source error.
        message: String,
        /// Where the error was raised.
        location: ErrorLocation,
    },
    /// A `wsl.exe` command, or the program it ran in the distro, exited with a failure.
    #[error("[Command Error]: {message} {location}")]
    Command {
        /// The command, its exit status and what it wrote to stderr.
        message: String,
        /// Where the error was raised.
        location: ErrorLocation,
    },
    /// The output of a `wsl.exe` command is not valid text in the expected encoding.
    #[error("[Decode Error]: {message} {location}")]
    Decode {
        /// What failed, followed by the source error.
        message: String,
        /// Where the error was raised.
        location: ErrorLocation,
    },
    /// A distro name is not valid.
    #[error("[InvalidDistroName Error]: {message} {location}")]
    InvalidDistroName {
        /// The name and why it is not valid.
        message: String,
        /// Where the error was raised.
        location: ErrorLocation,
    },
    /// A Windows path cannot be passed to the distro.
    #[error("[Path Error]: {message} {location}")]
    Path {
        /// The path and why it cannot be used.
        message: String,
        /// Where the error was raised.
        location: ErrorLocation,
    },
}

impl Error {
    /// Builds [`Error::Io`], recording the caller's location.
    #[track_caller]
    pub(crate) fn io(message: String) -> Self {
        Self::Io {
            message,
            location: ErrorLocation::from(std::panic::Location::caller()),
        }
    }

    /// Builds [`Error::Command`], recording the caller's location.
    #[track_caller]
    pub(crate) fn command(message: String) -> Self {
        Self::Command {
            message,
            location: ErrorLocation::from(std::panic::Location::caller()),
        }
    }

    /// Builds [`Error::Decode`], recording the caller's location.
    #[track_caller]
    pub(crate) fn decode(message: String) -> Self {
        Self::Decode {
            message,
            location: ErrorLocation::from(std::panic::Location::caller()),
        }
    }

    /// Builds [`Error::InvalidDistroName`], recording the caller's location.
    #[track_caller]
    pub(crate) fn invalid_distro_name(message: String) -> Self {
        Self::InvalidDistroName {
            message,
            location: ErrorLocation::from(std::panic::Location::caller()),
        }
    }

    /// Builds [`Error::Path`], recording the caller's location.
    #[track_caller]
    pub(crate) fn path(message: String) -> Self {
        Self::Path {
            message,
            location: ErrorLocation::from(std::panic::Location::caller()),
        }
    }
}
