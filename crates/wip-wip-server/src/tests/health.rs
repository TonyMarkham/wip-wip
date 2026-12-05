use crate::server::{VERSION, get_health};

use serde_json::json;

#[tokio::test]
async fn given_running_server_when_health_requested_then_matches_agreed_format() {
    // given
    let pid = std::process::id();

    // when
    let health = get_health().await.0;
    let value = serde_json::to_value(&health).unwrap();

    // then
    assert_eq!(
        value,
        json!({ "status": "ok", "version": VERSION, "pid": pid })
    );
}
