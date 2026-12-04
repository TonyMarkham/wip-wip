//! What every operation that talks to a remote shares: its libgit2
//! callbacks, the caller's cancel flag, and the outcome it ends with.

mod cancel_flag;
mod remote_access;
mod remote_outcome;

pub use crate::remote::remote_outcome::RemoteOutcome;

pub(crate) use crate::remote::{cancel_flag::CancelFlag, remote_access::RemoteAccess};
