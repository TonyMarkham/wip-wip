//! Protobuf messages the wip-wip client and server exchange, generated at
//! build time from `proto/wipwip.proto`.

#![deny(missing_docs)]

mod generated;
mod location;
mod login;

#[cfg(test)]
mod tests;

pub use crate::generated::{
    Branch, Branches, CredentialsNeeded, ErrorLocation, ErrorResponse, FetchRequest, FetchResponse,
    FetchSummary, GetBranchesRequest, GetBranchesResponse, HealthResponse, Login, RefUpdate,
    credentials_needed::Reason as CredentialsReason, fetch_response::Outcome as FetchOutcome,
    get_branches_response::Outcome as GetBranchesOutcome,
};
