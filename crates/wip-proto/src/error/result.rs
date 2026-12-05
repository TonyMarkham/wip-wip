/// The result of every fallible function in this crate.
pub type Result<T> = std::result::Result<T, crate::error::Error>;
