//! Git's names for things: object IDs, branch names, and the branches that
//! pair them.

mod branch;
mod branch_name;
mod object_id;

pub use crate::refs::{branch::Branch, branch_name::BranchName, object_id::ObjectId};
