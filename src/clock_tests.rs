use jiff::Timestamp;
use serde::{Deserialize, Serialize};

use super::{format_rfc3339, option_rfc3339, rfc3339, to_rfc3339};

fn at(seconds: i64, nanos: i32) -> Timestamp {
    Timestamp::new(seconds, nanos).expect("valid timestamp")
}

#[derive(Debug, PartialEq, Serialize, Deserialize)]
struct Row {
    #[serde(with = "rfc3339")]
    at: Timestamp,
    #[serde(default, with = "option_rfc3339")]
    maybe: Option<Timestamp>,
}

#[test]
fn json_matches_chrono_datetime_utc_output() {
    let cases = [
        (0, "2023-11-14T22:13:20Z"),
        (100_000_000, "2023-11-14T22:13:20.100Z"),
        (123_000_000, "2023-11-14T22:13:20.123Z"),
        (123_456_000, "2023-11-14T22:13:20.123456Z"),
        (123_456_789, "2023-11-14T22:13:20.123456789Z"),
    ];
    for (nanos, text) in cases {
        let row = Row {
            at: at(1_700_000_000, nanos),
            maybe: Some(at(1_700_000_000, nanos)),
        };
        let json = serde_json::to_string(&row).expect("serialize row");
        assert_eq!(json, format!(r#"{{"at":"{text}","maybe":"{text}"}}"#));
        assert_eq!(serde_json::from_str::<Row>(&json).expect("parse row"), row);
    }
}

#[test]
fn optional_timestamp_is_null_or_absent_when_missing() {
    let row = Row {
        at: at(1_700_000_000, 0),
        maybe: None,
    };
    let json = serde_json::to_string(&row).expect("serialize row");
    assert_eq!(json, r#"{"at":"2023-11-14T22:13:20Z","maybe":null}"#);
    let absent = r#"{"at":"2023-11-14T22:13:20Z"}"#;
    assert_eq!(serde_json::from_str::<Row>(absent).expect("parse row"), row);
}

#[test]
fn deserialize_accepts_offsets_and_rejects_garbage() {
    let offset = r#"{"at":"2023-11-15T00:13:20+02:00"}"#;
    let row: Row = serde_json::from_str(offset).expect("parse row");
    assert_eq!(row.at, at(1_700_000_000, 0));
    assert!(serde_json::from_str::<Row>(r#"{"at":"yesterday"}"#).is_err());
}

#[test]
fn format_rfc3339_keeps_fraction_positive_before_epoch() {
    assert_eq!(
        format_rfc3339(at(-2, -500_000_000)),
        "1969-12-31T23:59:57.500Z"
    );
    assert_eq!(
        format_rfc3339(at(-1, -500_000_000)),
        "1969-12-31T23:59:58.500Z"
    );
}

#[test]
fn to_rfc3339_matches_chrono_offset_form() {
    assert_eq!(
        to_rfc3339(at(1_700_000_000, 0)),
        "2023-11-14T22:13:20+00:00"
    );
    assert_eq!(
        to_rfc3339(at(1_700_000_000, 123_000_000)),
        "2023-11-14T22:13:20.123+00:00"
    );
    assert_eq!(
        to_rfc3339(at(1_700_000_000, 123_456_000)),
        "2023-11-14T22:13:20.123456+00:00"
    );
    assert_eq!(
        to_rfc3339(at(1_700_000_000, 123_456_789)),
        "2023-11-14T22:13:20.123456789+00:00"
    );
}

#[test]
fn to_rfc3339_keeps_fraction_positive_before_epoch() {
    assert_eq!(
        to_rfc3339(at(-1, -500_000_000)),
        "1969-12-31T23:59:58.500+00:00"
    );
}

#[test]
fn workspace_json_pins_the_model_timestamp_shape() {
    let stamp = at(1_700_000_000, 123_000_000);
    let workspace = crate::workspaces::Workspace {
        id: "one".into(),
        name: "Workspace one".into(),
        created_by: "auth0|owner".into(),
        archived_at: None,
        created_at: stamp,
        updated_at: stamp,
        registry_url: None,
    };
    let json = serde_json::to_string(&workspace).expect("serialize workspace");
    assert_eq!(
        json,
        r#"{"id":"one","name":"Workspace one","created_by":"auth0|owner","archived_at":null,"created_at":"2023-11-14T22:13:20.123Z","updated_at":"2023-11-14T22:13:20.123Z","registry_url":null}"#
    );
    let parsed: crate::workspaces::Workspace =
        serde_json::from_str(&json).expect("parse workspace");
    assert_eq!(parsed.created_at, stamp);
}
