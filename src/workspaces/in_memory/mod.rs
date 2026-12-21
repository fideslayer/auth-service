#[cfg(test)]
mod invitation_expiry_tests;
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
    stored_grant::StoredGrant,
};

#[derive(Default)]
pub struct InMemoryWorkspaceRepository {
    pub(in crate::workspaces) state: RwLock<InMemoryWorkspaceState>,
}

#[derive(Default)]
pub(in crate::workspaces) struct InMemoryWorkspaceState {
    pub(in crate::workspaces) workspaces: HashMap<String, Workspace>,
    pub(in crate::workspaces) defaults: HashMap<String, String>,
    pub(in crate::workspaces) memberships: HashMap<(String, String), WorkspaceMembership>,
    /// Keyed by (`workspace_id`, email), like the Postgres primary key.
    pub(in crate::workspaces) invitations: HashMap<(String, String), WorkspaceInvitation>,
    pub(in crate::workspaces) member_access: HashMap<(String, String), MemberAccess>,
    pub(in crate::workspaces) agent_access: HashMap<(String, String), AgentAccess>,
    /// Rows of agents and keys, keyed by (`workspace_id`, principal kind, principal id).
    pub(in crate::workspaces) principal_grants: HashMap<(String, &'static str, String), Vec<Grant>>,
    /// Rows written through the repository, with their ids, by workspace.
    pub(in crate::workspaces) written_grants: Vec<(String, StoredGrant)>,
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

    pub(in crate::workspaces) fn principal_grants(
        &self,
        workspace: &str,
        kind: &'static str,
        id: &str,
    ) -> Vec<Grant> {
        let state = self.state.read().unwrap();
        let mut grants = state
            .principal_grants
            .get(&(workspace.into(), kind, id.into()))
            .cloned()
            .unwrap_or_default();
        let written = state
            .written_grants
            .iter()
            .filter(|(w, stored)| {
                w == workspace && stored.kind.as_str() == kind && stored.principal_id == id
            })
            .map(|(_, stored)| stored.grant.clone());
        grants.extend(written);
        grants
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
