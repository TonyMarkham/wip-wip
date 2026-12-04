//! The server's HTTP routes, and the content type of their bodies.
//!
//! The single source of truth for both sides: the server registers these
//! paths and the client sends to them, so the two can't drift apart.

/// `GET`: replies with a `HealthResponse` (the server's process ID).
pub const HEALTH_PATH: &str = "/health";

/// `POST`: takes a `GetBranchesRequest`, replies with a
/// `GetBranchesResponse`.
pub const GET_BRANCHES_PATH: &str = "/get-branches";

/// `POST`: takes a `FetchRequest`, replies with a `FetchResponse`.
pub const FETCH_PATH: &str = "/fetch";

/// `Content-Type` of protobuf request bodies.
pub const PROTOBUF_CONTENT_TYPE: &str = "application/x-protobuf";
