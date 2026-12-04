//! The operations this crate offers, and the [`Remote`](crate::Remote)
//! builder they run on. Each operation is an `impl` block on the remote in
//! a file of its own, and only for the kind of remote that can run it.

mod detached;
mod fetch;
mod fetch_summary;
mod in_repo;
mod remote;
mod remote_branches;

pub use crate::ops::{
    detached::Detached, fetch_summary::FetchSummary, in_repo::InRepo, remote::Remote,
};
