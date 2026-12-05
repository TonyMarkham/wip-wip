pub mod result;

// ---------------------------------------------------------------------------------------------- //

use error_location::ErrorLocation;

/// Every error this crate reports.
#[derive(Debug, thiserror::Error)]
pub enum Error {
    /// Reading or writing a frame on the byte stream failed.
    #[error("[Io Error]: {message} {location}")]
    Io {
        /// What failed, followed by the source error.
        message: String,
        /// Where the error was raised.
        location: ErrorLocation,
    },
    /// A frame is longer than the maximum frame size.
    #[error("[FrameTooLarge Error]: {message} {location}")]
    FrameTooLarge {
        /// The frame's length and the limit it breaks.
        message: String,
        /// Where the error was raised.
        location: ErrorLocation,
    },
    /// A frame's bytes are not a valid encoded `Envelope`.
    #[error("[Decode Error]: {message} {location}")]
    Decode {
        /// What failed, followed by the source error.
        message: String,
        /// Where the error was raised.
        location: ErrorLocation,
    },
    /// An `Envelope` could not be encoded.
    #[error("[Encode Error]: {message} {location}")]
    Encode {
        /// What failed, followed by the source error.
        message: String,
        /// Where the error was raised.
        location: ErrorLocation,
    },
    /// A request id is not valid.
    #[error("[InvalidRequestId Error]: {message} {location}")]
    InvalidRequestId {
        /// The id and why it is not valid.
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

    /// Builds [`Error::FrameTooLarge`], recording the caller's location.
    #[track_caller]
    pub(crate) fn frame_too_large(message: String) -> Self {
        Self::FrameTooLarge {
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

    /// Builds [`Error::Encode`], recording the caller's location.
    #[track_caller]
    pub(crate) fn encode(message: String) -> Self {
        Self::Encode {
            message,
            location: ErrorLocation::from(std::panic::Location::caller()),
        }
    }

    /// Builds [`Error::InvalidRequestId`], recording the caller's location.
    #[track_caller]
    pub(crate) fn invalid_request_id(message: String) -> Self {
        Self::InvalidRequestId {
            message,
            location: ErrorLocation::from(std::panic::Location::caller()),
        }
    }
}
