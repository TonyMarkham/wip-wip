use crate::{RefChange, RefName};

/// One ref an operation changed, and how.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RefUpdate {
    /// The ref's full name, such as `refs/remotes/origin/main`.
    pub name: RefName,
    /// What happened to it.
    pub change: RefChange,
}
