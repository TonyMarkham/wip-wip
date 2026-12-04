use crate::ObjectId;

/// How an operation changed one ref.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RefChange {
    /// The ref is new.
    Created {
        /// The object it points at.
        new: ObjectId,
    },
    /// The ref now points somewhere else.
    Moved {
        /// The object it pointed at before.
        old: ObjectId,
        /// The object it points at now.
        new: ObjectId,
    },
    /// The ref is gone.
    Deleted {
        /// The object it pointed at before.
        old: ObjectId,
    },
}

impl RefChange {
    /// From libgit2's pair of IDs, where an all-zero ID means no object.
    /// `None` when both are zero, which libgit2 never reports.
    #[must_use]
    pub(crate) fn from_oids(old: git2::Oid, new: git2::Oid) -> Option<Self> {
        match (old.is_zero(), new.is_zero()) {
            (true, false) => Some(Self::Created {
                new: ObjectId::from_oid(new),
            }),
            (false, false) => Some(Self::Moved {
                old: ObjectId::from_oid(old),
                new: ObjectId::from_oid(new),
            }),
            (false, true) => Some(Self::Deleted {
                old: ObjectId::from_oid(old),
            }),
            (true, true) => None,
        }
    }
}
