use crate::RefUpdate;

/// What a fetch changed.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct FetchSummary {
    /// One per changed ref, in the order libgit2 reported them. Empty when
    /// the repository was already up to date.
    pub updates: Vec<RefUpdate>,
}
