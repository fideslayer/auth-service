//! Serializes API timestamps exactly as chrono's `DateTime<Utc>` serde did, so JSON stays stable.

use jiff::Timestamp;
use serde::{de::Error, Deserialize, Deserializer, Serializer};

/// Formats like chrono's `to_rfc3339_opts(SecondsFormat::AutoSi, true)`: `Z` and 0, 3, 6 or 9 fraction digits.
fn format_rfc3339(ts: Timestamp) -> String {
    let base = ts
        .to_zoned_datetime(jiff::tz::TimeZone::UTC)
        .strftime("%Y-%m-%dT%H:%M:%S")
        .to_string();
    // jiff gives negative nanoseconds before 1970; chrono's fraction is always positive.
    let digits = format!("{:09}", ts.subsec_nanosecond().rem_euclid(1_000_000_000));
    let width = match digits.trim_end_matches('0').len() {
        0 => 0,
        1..=3 => 3,
        4..=6 => 6,
        _ => 9,
    };
    if width == 0 {
        format!("{base}Z")
    } else {
        format!("{base}.{}Z", &digits[..width])
    }
}

/// Formats like chrono's `to_rfc3339`: the same fraction digits with a `+00:00` offset.
pub(crate) fn to_rfc3339(ts: Timestamp) -> String {
    let text = format_rfc3339(ts);
    let base = text
        .strip_suffix('Z')
        .expect("format_rfc3339 always ends with Z");
    format!("{base}+00:00")
}

fn parse<E: Error>(text: &str) -> Result<Timestamp, E> {
    text.parse().map_err(E::custom)
}

/// `serde(with)` module for a required timestamp field.
pub(crate) mod rfc3339 {
    use super::*;

    pub(crate) fn serialize<S: Serializer>(
        ts: &Timestamp,
        serializer: S,
    ) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(&format_rfc3339(*ts))
    }

    pub(crate) fn deserialize<'de, D: Deserializer<'de>>(
        deserializer: D,
    ) -> Result<Timestamp, D::Error> {
        parse(&String::deserialize(deserializer)?)
    }
}

/// `serde(with)` module for an optional timestamp field; pair it with `serde(default)`.
pub(crate) mod option_rfc3339 {
    use super::*;

    pub(crate) fn serialize<S: Serializer>(
        ts: &Option<Timestamp>,
        serializer: S,
    ) -> Result<S::Ok, S::Error> {
        match ts {
            Some(ts) => serializer.serialize_some(&format_rfc3339(*ts)),
            None => serializer.serialize_none(),
        }
    }

    pub(crate) fn deserialize<'de, D: Deserializer<'de>>(
        deserializer: D,
    ) -> Result<Option<Timestamp>, D::Error> {
        Option::<String>::deserialize(deserializer)?
            .map(|text| parse(&text))
            .transpose()
    }
}

#[cfg(test)]
#[path = "clock_tests.rs"]
mod tests;

#[cfg(test)]
#[path = "clock_input_tests.rs"]
mod input_tests;
