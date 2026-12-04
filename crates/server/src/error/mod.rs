pub(crate) mod result;

use git_ops::GitError;
use proto::ErrorResponse;

use axum::{
    http::StatusCode,
    response::{IntoResponse, Response},
};
use axum_extra::protobuf::Protobuf;
use error_location::ErrorLocation;
use std::panic::Location;

/// Errors raised by the server. Each records where it was raised.
#[derive(Debug, thiserror::Error)]
pub(crate) enum Error {
    /// The single-server lock could not be taken.
    #[error("{message} {location}")]
    Lock {
        message: String,
        location: ErrorLocation,
    },
    /// The tokio runtime could not be started.
    #[error("{message} {location}")]
    Runtime {
        message: String,
        location: ErrorLocation,
    },
    /// The local socket could not be bound.
    #[error("{message} {location}")]
    Bind {
        message: String,
        location: ErrorLocation,
    },
    /// Serving HTTP stopped with an error.
    #[error("{message} {location}")]
    Serve {
        message: String,
        location: ErrorLocation,
    },
    /// The client's request was not valid.
    #[error("{message} {location}")]
    InvalidRequest {
        message: String,
        location: ErrorLocation,
    },
    /// The git work failed. Its message and location are git-ops' own:
    /// where the failure happened, not where the server passed it on.
    #[error(transparent)]
    Git { source: GitError },
    /// A blocking task stopped before it finished.
    #[error("{message} {location}")]
    Task {
        message: String,
        location: ErrorLocation,
    },
}

impl Error {
    #[track_caller]
    pub(crate) fn lock(message: impl Into<String>) -> Self {
        Self::Lock {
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
    pub(crate) fn bind(message: impl Into<String>) -> Self {
        Self::Bind {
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

    #[track_caller]
    pub(crate) fn invalid_request(message: impl Into<String>) -> Self {
        Self::InvalidRequest {
            message: message.into(),
            location: ErrorLocation::from(Location::caller()),
        }
    }

    /// Not `#[track_caller]`: the location that matters is the one git-ops
    /// recorded.
    pub(crate) fn git(source: GitError) -> Self {
        Self::Git { source }
    }

    #[track_caller]
    pub(crate) fn task(message: impl Into<String>) -> Self {
        Self::Task {
            message: message.into(),
            location: ErrorLocation::from(Location::caller()),
        }
    }

    /// HTTP status the client gets for this error.
    fn status(&self) -> StatusCode {
        match self {
            Self::InvalidRequest { .. } => StatusCode::BAD_REQUEST,
            Self::Git { source } => match source {
                // Raised parsing names, IDs and paths: the ones the server
                // parses come from the request.
                GitError::InvalidObjectId { .. }
                | GitError::InvalidBranchName { .. }
                | GitError::InvalidRefName { .. }
                | GitError::InvalidRemoteName { .. }
                | GitError::InvalidRepoPath { .. } => StatusCode::BAD_REQUEST,
                // The URL passed the server's checks, or came from the
                // repository's config, but libgit2 or this server refused it.
                GitError::InvalidRemote { .. } => StatusCode::BAD_REQUEST,
                // The request named a repository or remote that isn't there.
                GitError::OpenRepo { .. } | GitError::FindRemote { .. } => StatusCode::NOT_FOUND,
                // The remote repository, not this server, failed or refused.
                GitError::Connect { .. } | GitError::ReadRefs { .. } | GitError::Fetch { .. } => {
                    StatusCode::BAD_GATEWAY
                }
                // Raised only once the client has gone, so nobody reads it.
                GitError::Cancelled { .. } => StatusCode::INTERNAL_SERVER_ERROR,
            },
            Self::Lock { .. }
            | Self::Runtime { .. }
            | Self::Bind { .. }
            | Self::Serve { .. }
            | Self::Task { .. } => StatusCode::INTERNAL_SERVER_ERROR,
        }
    }

    fn into_parts(self) -> (String, ErrorLocation) {
        match self {
            Self::Lock { message, location }
            | Self::Runtime { message, location }
            | Self::Bind { message, location }
            | Self::Serve { message, location }
            | Self::InvalidRequest { message, location }
            | Self::Task { message, location } => (message, location),
            Self::Git { source } => (source.message().to_owned(), source.location()),
        }
    }
}

/// A failed request answers with the error's status and an `ErrorResponse`
/// carrying the message and where the server raised it. The error is logged
/// here, once.
impl IntoResponse for Error {
    fn into_response(self) -> Response {
        tracing::error!(error = %self, "request failed");
        let status = self.status();
        let (message, location) = self.into_parts();
        let body = ErrorResponse {
            message,
            location: Some(location.into()),
        };
        (status, Protobuf(body)).into_response()
    }
}
