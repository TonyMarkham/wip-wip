pub mod result;

// ---------------------------------------------------------------------------------------------- //

use error_location::ErrorLocation;

/// Every error this crate reports.
#[derive(Debug, thiserror::Error)]
pub enum Error {
    /// Reaching the distro through `wsl.exe` failed.
    #[error("[Transport Error]: {message} {location}")]
    Transport {
        /// What failed, followed by the source error.
        message: String,
        /// Where the error was raised.
        location: ErrorLocation,
    },
    /// Sending a request to the server or reading its response failed, or the response was not
    /// the expected one.
    #[error("[Protocol Error]: {message} {location}")]
    Protocol {
        /// What failed, followed by the source error.
        message: String,
        /// Where the error was raised.
        location: ErrorLocation,
    },
    /// The named distro is not installed.
    #[error("[UnknownDistro Error]: {message} {location}")]
    UnknownDistro {
        /// The name and the installed distros.
        message: String,
        /// Where the error was raised.
        location: ErrorLocation,
    },
    /// The distro runs on an architecture the server is not built for.
    #[error("[UnsupportedArch Error]: {message} {location}")]
    UnsupportedArch {
        /// The distro's architecture and the supported one.
        message: String,
        /// Where the error was raised.
        location: ErrorLocation,
    },
    /// The server binary to install could not be read.
    #[error("[ServerBinary Error]: {message} {location}")]
    ServerBinary {
        /// What failed, followed by the source error.
        message: String,
        /// Where the error was raised.
        location: ErrorLocation,
    },
    /// Writing to stdout failed.
    #[error("[Output Error]: {message} {location}")]
    Output {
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
}

impl Error {
    /// Builds [`Error::Transport`], recording the caller's location.
    #[track_caller]
    pub(crate) fn transport(message: String) -> Self {
        Self::Transport {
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

    /// Builds [`Error::UnknownDistro`], recording the caller's location.
    #[track_caller]
    pub(crate) fn unknown_distro(message: String) -> Self {
        Self::UnknownDistro {
            message,
            location: ErrorLocation::from(std::panic::Location::caller()),
        }
    }

    /// Builds [`Error::UnsupportedArch`], recording the caller's location.
    #[track_caller]
    pub(crate) fn unsupported_arch(message: String) -> Self {
        Self::UnsupportedArch {
            message,
            location: ErrorLocation::from(std::panic::Location::caller()),
        }
    }

    /// Builds [`Error::ServerBinary`], recording the caller's location.
    #[track_caller]
    pub(crate) fn server_binary(message: String) -> Self {
        Self::ServerBinary {
            message,
            location: ErrorLocation::from(std::panic::Location::caller()),
        }
    }

    /// Builds [`Error::Output`], recording the caller's location.
    #[track_caller]
    pub(crate) fn output(message: String) -> Self {
        Self::Output {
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
}
