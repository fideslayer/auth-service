use sqlx::types::time::OffsetDateTime;

use crate::timestamps::timestamp_from;
use crate::workspaces::Workspace;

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

pub(super) fn workspace_from(value: WorkspaceRow) -> Result<Workspace, sqlx::Error> {
    Ok(Workspace {
        id: value.id,
        name: value.name,
        created_by: value.created_by,
        archived_at: value.archived_at.map(timestamp_from).transpose()?,
        created_at: timestamp_from(value.created_at)?,
        updated_at: timestamp_from(value.updated_at)?,
        registry_url: value.registry_url,
    })
}
