mod lifecycle;
mod memberships;
mod workspaces;

use std::{collections::HashMap, sync::RwLock};

use super::{Workspace, WorkspaceMembership};

#[derive(Default)]
pub struct InMemoryWorkspaceRepository {
    pub(super) state: RwLock<InMemoryWorkspaceState>,
}

#[derive(Default)]
pub(super) struct InMemoryWorkspaceState {
    pub(super) workspaces: HashMap<String, Workspace>,
    pub(super) defaults: HashMap<String, String>,
    pub(super) memberships: HashMap<(String, String), WorkspaceMembership>,
}

impl InMemoryWorkspaceRepository {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn seed_workspace(&self, workspace: Workspace) {
        self.state
            .write()
            .unwrap()
            .workspaces
            .insert(workspace.id.clone(), workspace);
    }

    pub fn seed_membership(&self, membership: WorkspaceMembership) {
        self.state.write().unwrap().memberships.insert(
            (membership.workspace_id.clone(), membership.user_id.clone()),
            membership,
        );
    }
}
