use proto::HealthResponse;

use axum_extra::protobuf::Protobuf;

/// `GET /health`: this server's process ID. `message` stays empty until
/// the server has something to report.
pub(crate) async fn health() -> Protobuf<HealthResponse> {
    Protobuf(HealthResponse {
        pid: std::process::id(),
        message: None,
    })
}
