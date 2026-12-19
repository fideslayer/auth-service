mod grant_repository;
mod invitations;
mod lifecycle;
mod memberships;
mod user_deletion;
#[cfg(test)]
mod user_deletion_tests;
mod workspaces;

use std::{collections::HashMap, sync::RwLock};

use super::{Workspace, WorkspaceInvitation, WorkspaceMembership};
use crate::authorization::{
    grant_rules::{AgentAccess, MemberAccess},
    grants::Grant,
};

#[derive(Default)]
pub struct InMemoryWorkspaceRepository {
    pub(super) state: RwLock<InMemoryWorkspaceState>,
}

#[derive(Default)]
pub(super) struct InMemoryWorkspaceState {
    pub(super) workspaces: HashMap<String, Workspace>,
    pub(super) defaults: HashMap<String, String>,
    pub(super) memberships: HashMap<(String, String), WorkspaceMembership>,
    /// Keyed by (`workspace_id`, email), like the Postgres primary key.
    pub(super) invitations: HashMap<(String, String), WorkspaceInvitation>,
    pub(super) member_access: HashMap<(String, String), MemberAccess>,
    pub(super) agent_access: HashMap<(String, String), AgentAccess>,
    /// Rows of agents and keys, keyed by (`workspace_id`, principal kind, principal id).
    pub(super) principal_grants: HashMap<(String, &'static str, String), Vec<Grant>>,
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

    pub fn seed_agent_access(&self, workspace: &str, agent: &str, access: AgentAccess) {
        self.state
            .write()
            .unwrap()
            .agent_access
            .insert((workspace.into(), agent.into()), access);
    }

    pub fn seed_agent_grants(&self, workspace: &str, agent: &str, grants: Vec<Grant>) {
        self.seed_principal_grants(workspace, "agent", agent, grants);
    }

    pub fn seed_key_grants(&self, workspace: &str, key: &str, grants: Vec<Grant>) {
        self.seed_principal_grants(workspace, "key", key, grants);
    }

    fn seed_principal_grants(
        &self,
        workspace: &str,
        kind: &'static str,
        id: &str,
        grants: Vec<Grant>,
    ) {
        self.state
            .write()
            .unwrap()
            .principal_grants
            .insert((workspace.into(), kind, id.into()), grants);
    }

    pub(super) fn principal_grants(
        &self,
        workspace: &str,
        kind: &'static str,
        id: &str,
    ) -> Vec<Grant> {
        let state = self.state.read().unwrap();
        state
            .principal_grants
            .get(&(workspace.into(), kind, id.into()))
            .cloned()
            .unwrap_or_default()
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
