use jiff::Timestamp;
use sqlx::types::time::OffsetDateTime;

// TIMESTAMPTZ <-> jiff::Timestamp through unix nanoseconds. A value outside
// jiff's range is a sqlx error, as the old jiff-sqlx decode reported it.
pub(crate) fn timestamp_from(value: OffsetDateTime) -> Result<Timestamp, sqlx::Error> {
    Timestamp::from_nanosecond(value.unix_timestamp_nanos())
        .map_err(|error| sqlx::Error::Decode(Box::new(error)))
}

pub(crate) fn offset_from(value: Timestamp) -> Result<OffsetDateTime, sqlx::Error> {
    OffsetDateTime::from_unix_timestamp_nanos(value.as_nanosecond())
        .map_err(|error| sqlx::Error::Encode(Box::new(error)))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_value_beyond_jiff_range_is_a_decode_error() {
        // 9999-12-31T23:59:59Z: time can hold it, jiff cannot.
        let out_of_range = OffsetDateTime::from_unix_timestamp(253_402_300_799).unwrap();
        assert!(matches!(
            timestamp_from(out_of_range),
            Err(sqlx::Error::Decode(_))
        ));
    }
}
