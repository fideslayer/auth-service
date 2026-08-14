mod defaults;
mod invitation_claims;
mod invitations;
mod repository;

use std::{collections::HashMap, sync::RwLock};

pub(super) use super::postgres::generated_workspace_id;
use super::{Workspace, WorkspaceInvitation};

#[derive(Default)]
pub struct InMemoryWorkspaceRepository {
    pub(super) state: RwLock<InMemoryWorkspaceState>,
}

#[derive(Default)]
pub(super) struct InMemoryWorkspaceState {
    pub(super) workspaces: HashMap<String, Workspace>,
    pub(super) defaults: HashMap<String, String>,
    pub(super) invitations: HashMap<String, WorkspaceInvitation>,
}

impl InMemoryWorkspaceRepository {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn seed_workspace(&self, workspace: Workspace) {
        self.state
            .write()
            .expect("workspace state write lock")
            .workspaces
            .insert(workspace.id.clone(), workspace);
    }
}
