use crate::error::Error;

/// Result type of this crate.
pub(crate) type Result<T> = std::result::Result<T, Error>;
