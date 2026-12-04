use crate::{BranchName, ObjectId};

/// A branch: a ref under `refs/heads/`, and the commit it points at.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Branch {
    /// The branch's name, without `refs/heads/`.
    pub name: BranchName,
    /// The commit at the branch's tip.
    pub commit: ObjectId,
}
