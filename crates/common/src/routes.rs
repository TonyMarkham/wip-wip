/// `GET`: replies with a `HealthResponse` (the server's process ID).
pub const HEALTH_PATH: &str = "/health";

/// `POST`: takes a `GetBranchesRequest`, replies with a
/// `GetBranchesResponse`.
pub const GET_BRANCHES_PATH: &str = "/get-branches";

/// `Content-Type` of protobuf request bodies.
pub const PROTOBUF_CONTENT_TYPE: &str = "application/x-protobuf";
