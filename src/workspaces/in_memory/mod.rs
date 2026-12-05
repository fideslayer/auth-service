mod lifecycle;
mod memberships;
mod workspaces;

use std::{collections::HashMap, sync::RwLock};

use super::{Workspace, WorkspaceMembership};
use crate::authorization::grant_rules::MemberAccess;

#[derive(Default)]
pub struct InMemoryWorkspaceRepository {
    pub(super) state: RwLock<InMemoryWorkspaceState>,
}

#[derive(Default)]
pub(super) struct InMemoryWorkspaceState {
    pub(super) workspaces: HashMap<String, Workspace>,
    pub(super) defaults: HashMap<String, String>,
    pub(super) memberships: HashMap<(String, String), WorkspaceMembership>,
    pub(super) member_access: HashMap<(String, String), MemberAccess>,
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

    pub fn seed_member_access(&self, workspace: &str, user: &str, access: MemberAccess) {
        self.state
            .write()
            .unwrap()
            .member_access
            .insert((workspace.into(), user.into()), access);
    }

    pub fn seed_membership(&self, membership: WorkspaceMembership) {
        self.state.write().unwrap().memberships.insert(
            (membership.workspace_id.clone(), membership.user_id.clone()),
            membership,
        );
    }
}
