//! Git's names for things and the changes to them: object IDs, ref,
//! branch and remote names, branches, and ref updates.

mod branch;
mod branch_name;
mod object_id;
mod ref_change;
mod ref_name;
mod ref_update;
mod remote_name;

pub use crate::refs::{
    branch::Branch, branch_name::BranchName, object_id::ObjectId, ref_change::RefChange,
    ref_name::RefName, ref_update::RefUpdate, remote_name::RemoteName,
};
