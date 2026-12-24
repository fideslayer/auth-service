use super::InMemoryWorkspaceRepository;
use crate::authorization::{
    grant_rules::{AgentAccess, MemberAccess, PermissionsMode},
    stored_grant::PrincipalKind,
};
use crate::error::ServiceError;
use crate::workspaces::{WorkspaceMembership, WorkspaceRole};

impl InMemoryWorkspaceRepository {
    pub(super) async fn get_agent_access(
        &self,
        workspace: &str,
        agent: &str,
    ) -> Result<Option<AgentAccess>, ServiceError> {
        Ok(self
            .state
            .read()
            .unwrap()
            .agent_access
            .get(&(workspace.into(), agent.into()))
            .cloned())
    }

    pub(super) async fn get_member_access(
        &self,
        workspace: &str,
        user: &str,
    ) -> Result<Option<MemberAccess>, ServiceError> {
        let state = self.state.read().unwrap();
        let key = (workspace.to_string(), user.to_string());
        if !state.memberships.contains_key(&key) {
            return Ok(None);
        }
        let mut access = state
            .member_access
            .get(&key)
            .cloned()
            .unwrap_or(MemberAccess {
                mode: PermissionsMode::DefaultFull,
                grants: Vec::new(),
            });
        let written = state
            .written_grants
            .iter()
            .filter(|(w, stored)| {
                w == workspace
                    && stored.kind == PrincipalKind::Person
                    && stored.principal_id == user
            })
            .map(|(_, stored)| stored.grant.clone());
        access.grants.extend(written);
        Ok(Some(access))
    }

    pub(super) async fn count_memberships(&self, workspace: &str) -> Result<usize, ServiceError> {
        Ok(self
            .state
            .read()
            .unwrap()
            .memberships
            .values()
            .filter(|membership| membership.workspace_id == workspace)
            .count())
    }

    pub(super) async fn list_user_workspaces(
        &self,
        user: &str,
    ) -> Result<Vec<crate::workspaces::Workspace>, ServiceError> {
        let state = self.state.read().unwrap();
        Ok(state
            .memberships
            .values()
            .filter(|membership| membership.user_id == user)
            .filter_map(|membership| state.workspaces.get(&membership.workspace_id))
            .filter(|workspace| workspace.archived_at.is_none())
            .cloned()
            .collect())
    }

    pub(super) async fn get_membership(
        &self,
        workspace: &str,
        user: &str,
    ) -> Result<Option<WorkspaceMembership>, ServiceError> {
        Ok(self
            .state
            .read()
            .unwrap()
            .memberships
            .get(&(workspace.into(), user.into()))
            .cloned())
    }

    pub(super) async fn list_memberships(
        &self,
        workspace: &str,
    ) -> Result<Vec<WorkspaceMembership>, ServiceError> {
        Ok(self
            .state
            .read()
            .unwrap()
            .memberships
            .values()
            .filter(|membership| membership.workspace_id == workspace)
            .cloned()
            .collect())
    }

    pub(super) async fn upsert_membership(
        &self,
        membership: WorkspaceMembership,
    ) -> Result<WorkspaceMembership, ServiceError> {
        self.state.write().unwrap().memberships.insert(
            (membership.workspace_id.clone(), membership.user_id.clone()),
            membership.clone(),
        );
        Ok(membership)
    }

    pub(super) async fn update_membership(
        &self,
        workspace: &str,
        user: &str,
        role: WorkspaceRole,
    ) -> Result<Option<WorkspaceMembership>, ServiceError> {
        let mut state = self.state.write().unwrap();
        let Some(membership) = state.memberships.get_mut(&(workspace.into(), user.into())) else {
            return Ok(None);
        };
        membership.role = role;
        Ok(Some(membership.clone()))
    }

    pub(super) async fn delete_membership(
        &self,
        workspace: &str,
        user: &str,
    ) -> Result<Option<WorkspaceMembership>, ServiceError> {
        let mut state = self.state.write().unwrap();
        let removed = state.memberships.remove(&(workspace.into(), user.into()));
        if removed.is_some() {
            Self::drop_member_rows(&mut state, workspace, user);
        }
        Ok(removed)
    }
}
