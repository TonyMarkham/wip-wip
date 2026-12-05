//! The protocol between `wip-client` and `wip-server`.
//!
//! Every message is an [`Envelope`] that carries a request [`id`](Envelope::id) and one
//! [`Payload`]. A response carries the id of the request it answers. The messages are defined in
//! the .proto files under `proto/` and generated with prost and protox.
//!
//! Envelopes travel as frames: a 4-byte little-endian length followed by the encoded envelope,
//! never longer than [`MAX_FRAME_LEN`]. [`FramedStream`] reads and writes them on any byte
//! stream.
#![deny(missing_docs)]

mod error;
pub mod framing;
mod request_id;
pub mod v1;

// ---------------------------------------------------------------------------------------------- //

pub use crate::{
    error::{Error as WipProtoError, result::Result as WipProtoResult},
    framing::{FramedStream, MAX_FRAME_LEN},
    request_id::RequestId,
    v1::{Envelope, HealthRequest, HealthResponse, HealthStatus, envelope::Payload},
};
