//! Protobuf messages the wip-wip client and server exchange, generated at
//! build time from `proto/wipwip.proto`.

#![deny(missing_docs)]

mod generated;
mod location;

#[cfg(test)]
mod tests;

pub use crate::generated::{
    Branch, ErrorLocation, ErrorResponse, GetBranchesRequest, GetBranchesResponse, HealthResponse,
};
