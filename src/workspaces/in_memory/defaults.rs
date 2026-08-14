use std::sync::RwLock;

use chrono::Utc;

use super::{generated_workspace_id, InMemoryWorkspaceState};
use crate::{
    error::ServiceError,
    workspaces::{CreateWorkspaceInput, ProvisionedWorkspace, Workspace},
};

pub(super) fn provision_default_workspace(
    state: &RwLock<InMemoryWorkspaceState>,
    input: CreateWorkspaceInput,
) -> Result<ProvisionedWorkspace, ServiceError> {
    let mut state = state.write().expect("workspace state write lock");
    if let Some(id) = state.defaults.get(&input.created_by) {
        return Ok(ProvisionedWorkspace {
            workspace: state.workspaces.get(id).expect("mapped workspace").clone(),
            created: false,
        });
    }
    let now = Utc::now();
    let workspace = Workspace {
        id: generated_workspace_id(),
        name: input.name,
        created_by: input.created_by.clone(),
        archived_at: None,
        created_at: now,
        updated_at: now,
    };
    state
        .workspaces
        .insert(workspace.id.clone(), workspace.clone());
    state
        .defaults
        .insert(input.created_by, workspace.id.clone());
    Ok(ProvisionedWorkspace {
        workspace,
        created: true,
    })
}
