use jiff::Timestamp;
use serde::Deserialize;

#[derive(Deserialize)]
struct Row {
    #[serde(with = "super::rfc3339")]
    at: Timestamp,
}

fn at(seconds: i64, nanos: i32) -> Timestamp {
    Timestamp::new(seconds, nanos).expect("valid timestamp")
}

#[test]
fn deserialize_pins_the_rfc3339_input_set() {
    // Pins the accepted spellings, so a jiff upgrade that changes the grammar fails here.
    let accepted = [
        ("2023-11-14T22:13:20Z", 0),
        ("2023-11-14T22:13:20.5Z", 500_000_000),
        ("2023-11-14T22:13:20.123456Z", 123_456_000),
        ("2023-11-14T22:13:20.123456789Z", 123_456_789),
        ("2023-11-14T22:13:20+00:00", 0),
        ("2023-11-14T17:13:20-05:00", 0),
        ("2023-11-15T03:43:20+05:30", 0),
        // Not RFC 3339 (it needs a colon), but jiff 1.1.1 accepts it today.
        ("2023-11-14T22:13:20+0000", 0),
    ];
    for (text, nanos) in accepted {
        let row: Row = serde_json::from_str(&format!(r#"{{"at":"{text}"}}"#))
            .unwrap_or_else(|err| panic!("{text} should parse: {err}"));
        assert_eq!(row.at, at(1_700_000_000, nanos), "{text}");
    }
    let rejected = [
        "2023-11-14T22:13:20",
        "2023-13-14T22:13:20Z",
        "2023-11-14T25:13:20Z",
        "2023-11-14",
        "",
    ];
    for text in rejected {
        assert!(
            serde_json::from_str::<Row>(&format!(r#"{{"at":"{text}"}}"#)).is_err(),
            "{text}"
        );
    }
}
