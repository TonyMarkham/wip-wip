pub mod result;

// ---------------------------------------------------------------------------------------------- //

use error_location::ErrorLocation;

/// Every error this crate reports.
#[derive(Debug, thiserror::Error)]
pub enum Error {
    /// Reading from or writing to stdio or the server's socket failed.
    #[error("[Io Error]: {message} {location}")]
    Io {
        /// What failed, followed by the source error.
        message: String,
        /// Where the error was raised.
        location: ErrorLocation,
    },
    /// The thread that copies stdin to the socket could not be started or did not finish.
    #[error("[Thread Error]: {message} {location}")]
    Thread {
        /// What failed, followed by the source error.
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

    /// Builds [`Error::Thread`], recording the caller's location.
    #[track_caller]
    pub(crate) fn thread(message: String) -> Self {
        Self::Thread {
            message,
            location: ErrorLocation::from(std::panic::Location::caller()),
        }
    }
}
