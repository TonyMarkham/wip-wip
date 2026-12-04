//! The git work wip-wip does, and nothing else: operations on repositories
//! and remotes, signing in to a remote, and asking the SSH agent why a
//! sign-in failed.
//!
//! Every function is synchronous and blocks, as libgit2 does. The caller
//! decides where it runs, and stops it early through an `&AtomicBool` that
//! is checked at libgit2's callbacks.
//!
//! The types here are this crate's own, never the wire format's: the server
//! converts them to protobuf messages.

#![deny(missing_docs)]

mod credentials;
mod error;
mod ops;
mod refs;
mod remote;
mod repository;

#[cfg(test)]
mod tests;

pub use crate::{
    credentials::{CredentialsNeeded, Login},
    error::{Error as GitError, result::Result as GitResult},
    ops::{Detached, FetchSummary, InRepo, Remote},
    refs::{Branch, BranchName, ObjectId, RefChange, RefName, RefUpdate, RemoteName},
    remote::RemoteOutcome,
    repository::{Repo, RepoPath},
};
