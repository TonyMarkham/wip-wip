use crate::{health::Health, health_status::HealthStatus};

#[test]
fn given_agreed_json_when_parsed_then_fields_are_read() {
    // given
    let json = r#"{"status":"ok","version":"0.1.0+a1b2c3d","pid":4321}"#;

    // when
    let health: Health = serde_json::from_str(json).unwrap();

    // then
    assert_eq!(health.status, HealthStatus::Ok);
    assert_eq!(health.version, "0.1.0+a1b2c3d");
    assert_eq!(health.pid, 4321);
}

#[test]
fn given_unknown_status_when_parsed_then_fails() {
    // given
    let json = r#"{"status":"sick","version":"0.1.0+a1b2c3d","pid":4321}"#;

    // when
    let result = serde_json::from_str::<Health>(json);

    // then
    assert!(result.is_err());
}

#[test]
fn given_health_when_displayed_then_reads_as_one_line() {
    // given
    let health = Health {
        status: HealthStatus::Ok,
        version: "0.1.0+a1b2c3d".to_owned(),
        pid: 4321,
    };

    // when
    let text = health.to_string();

    // then
    assert_eq!(text, "ok, version 0.1.0+a1b2c3d, pid 4321");
}
