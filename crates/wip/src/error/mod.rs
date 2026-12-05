pub mod result;

// ---------------------------------------------------------------------------------------------- //

use error_location::ErrorLocation;

#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("[App Error]: {message} {location}")]
    Spawn {
        message: String,
        location: ErrorLocation,
    },
}

impl Error {
    /// Builds [`Error::Spawn`], recording the caller's location.
    #[track_caller]
    pub(crate) fn app_error(message: String) -> Self {
        Self::Spawn {
            message,
            location: ErrorLocation::from(std::panic::Location::caller()),
        }
    }
}
