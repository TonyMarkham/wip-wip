pub mod result;

// ---------------------------------------------------------------------------------------------- //

use error_location::ErrorLocation;

/// Every error this crate reports.
#[derive(Debug, thiserror::Error)]
pub enum Error {
    /// A file, socket or process operation failed.
    #[error("[Io Error]: {message} {location}")]
    Io {
        /// What failed, followed by the source error.
        message: String,
        /// Where the error was raised.
        location: ErrorLocation,
    },
    /// Reading a request or writing a response on a client connection failed.
    #[error("[Protocol Error]: {message} {location}")]
    Protocol {
        /// What failed, followed by the source error.
        message: String,
        /// Where the error was raised.
        location: ErrorLocation,
    },
    /// Relaying bytes between stdio and the server socket failed.
    #[error("[Proxy Error]: {message} {location}")]
    Proxy {
        /// What failed, followed by the source error.
        message: String,
        /// Where the error was raised.
        location: ErrorLocation,
    },
    /// The server could not be started, or did not start listening in time.
    #[error("[Startup Error]: {message} {location}")]
    Startup {
        /// What failed, followed by the source error.
        message: String,
        /// Where the error was raised.
        location: ErrorLocation,
    },
    /// The tracing subscriber could not be set up.
    #[error("[Logging Error]: {message} {location}")]
    Logging {
        /// What failed, followed by the source error.
        message: String,
        /// Where the error was raised.
        location: ErrorLocation,
    },
    /// The binary was run on a platform it does not support.
    #[error("[UnsupportedPlatform Error]: {message} {location}")]
    UnsupportedPlatform {
        /// What was attempted and the platforms it supports.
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

    /// Builds [`Error::Protocol`], recording the caller's location.
    #[track_caller]
    pub(crate) fn protocol(message: String) -> Self {
        Self::Protocol {
            message,
            location: ErrorLocation::from(std::panic::Location::caller()),
        }
    }

    /// Builds [`Error::Proxy`], recording the caller's location.
    #[track_caller]
    pub(crate) fn proxy(message: String) -> Self {
        Self::Proxy {
            message,
            location: ErrorLocation::from(std::panic::Location::caller()),
        }
    }

    /// Builds [`Error::Startup`], recording the caller's location.
    #[track_caller]
    pub(crate) fn startup(message: String) -> Self {
        Self::Startup {
            message,
            location: ErrorLocation::from(std::panic::Location::caller()),
        }
    }

    /// Builds [`Error::Logging`], recording the caller's location.
    #[track_caller]
    pub(crate) fn logging(message: String) -> Self {
        Self::Logging {
            message,
            location: ErrorLocation::from(std::panic::Location::caller()),
        }
    }

    /// Builds [`Error::UnsupportedPlatform`], recording the caller's location. Only builds for
    /// platforms without Unix sockets report it.
    #[cfg(not(unix))]
    #[track_caller]
    pub(crate) fn unsupported_platform(message: String) -> Self {
        Self::UnsupportedPlatform {
            message,
            location: ErrorLocation::from(std::panic::Location::caller()),
        }
    }
}
