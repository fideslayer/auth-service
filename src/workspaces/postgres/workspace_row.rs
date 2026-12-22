use jiff::Timestamp;
use sqlx::types::time::OffsetDateTime;

use crate::workspaces::Workspace;

// TIMESTAMPTZ <-> jiff::Timestamp round-trips through unix nanoseconds. The only
// failure mode of from_nanosecond is values outside jiff's range, which a
// TIMESTAMPTZ column (bounded to ~292,000 years from the epoch) cannot hold.
pub(super) fn timestamp_from(offset: OffsetDateTime) -> Timestamp {
    Timestamp::from_nanosecond(offset.unix_timestamp_nanos()).expect("timestamp in range")
}

pub(super) fn offset_from(timestamp: Timestamp) -> OffsetDateTime {
    OffsetDateTime::from_unix_timestamp_nanos(timestamp.as_nanosecond())
        .expect("timestamp in range")
}

#[derive(sqlx::FromRow)]
pub(super) struct WorkspaceRow {
    id: String,
    name: String,
    created_by: String,
    archived_at: Option<OffsetDateTime>,
    created_at: OffsetDateTime,
    updated_at: OffsetDateTime,
    registry_url: Option<String>,
}

impl From<WorkspaceRow> for Workspace {
    fn from(value: WorkspaceRow) -> Self {
        Self {
            id: value.id,
            name: value.name,
            created_by: value.created_by,
            archived_at: value.archived_at.map(timestamp_from),
            created_at: timestamp_from(value.created_at),
            updated_at: timestamp_from(value.updated_at),
            registry_url: value.registry_url,
        }
    }
}
