use crate::{GitError, GitResult, error::Git2Message};

use std::{
    fmt::{Display, Formatter, Result as FormatResult},
    str::FromStr,
};

/// Hex digits in a SHA-1 object ID: 20 bytes, two digits each. This build
/// of libgit2 has no SHA-256 support (git2's `unstable-sha256` feature is
/// off), so every ID is SHA-1.
const SHA1_HEX_DIGITS: usize = 40;

/// The ID of a git object: a commit, tree, blob or tag. `Display` shows it
/// as lowercase hex, as git does.
///
/// Parsing takes the full ID only. libgit2 reads a shorter string as a
/// prefix and pads it with zeros, which names a different object.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct ObjectId(git2::Oid);

impl ObjectId {
    /// Not `From`: a trait impl would be public, and put git2 in this
    /// crate's API.
    #[must_use]
    pub(crate) fn from_oid(oid: git2::Oid) -> Self {
        Self(oid)
    }
}

impl Display for ObjectId {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> FormatResult {
        let Self(oid) = self;
        Display::fmt(oid, formatter)
    }
}

impl FromStr for ObjectId {
    type Err = GitError;

    fn from_str(s: &str) -> GitResult<Self> {
        if s.len() != SHA1_HEX_DIGITS {
            return Err(GitError::invalid_object_id(format!(
                "{s} is not a full object ID ({SHA1_HEX_DIGITS} hex digits)"
            )));
        }
        git2::Oid::from_str(s).map(Self).map_err(|e| {
            GitError::invalid_object_id(format!("{s} is not an object ID: {}", Git2Message(&e)))
        })
    }
}
