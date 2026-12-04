//! Protobuf messages the wip-wip client and server exchange, generated at
//! build time from `proto/wipwip.proto`.

#![deny(missing_docs)]

mod generated;
mod location;
mod login;

#[cfg(test)]
mod tests;

pub use crate::generated::{
    Branch, Branches, CredentialsNeeded, ErrorLocation, ErrorResponse, GetBranchesRequest,
    GetBranchesResponse, HealthResponse, Login, credentials_needed::Reason as CredentialsReason,
    get_branches_response::Outcome as GetBranchesOutcome,
};
