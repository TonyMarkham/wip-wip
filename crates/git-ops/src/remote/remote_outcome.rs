use crate::CredentialsNeeded;

/// What an operation that talks to a remote ends with, when it doesn't
/// fail: its result, or the credentials the remote wants. Every such
/// operation can stop at the second, so they all share this type.
#[derive(Debug, Clone, PartialEq, Eq)]
#[must_use]
pub enum RemoteOutcome<T> {
    /// The operation finished.
    Done(T),
    /// The remote wants credentials this crate could not supply.
    CredentialsNeeded(CredentialsNeeded),
}
