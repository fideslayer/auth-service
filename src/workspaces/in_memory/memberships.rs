use super::InMemoryWorkspaceRepository;
use crate::authorization::grant_rules::{AgentAccess, MemberAccess, PermissionsMode};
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
        Ok(Some(state.member_access.get(&key).cloned().unwrap_or(
            MemberAccess {
                mode: PermissionsMode::DefaultFull,
                grants: Vec::new(),
            },
        )))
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
        Ok(self
            .state
            .write()
            .unwrap()
            .memberships
            .remove(&(workspace.into(), user.into())))
    }

    pub(super) async fn delete_user(&self, user: &str) -> Result<Vec<String>, ServiceError> {
        let mut state = self.state.write().unwrap();
        let sole_owned: Vec<String> = state
            .memberships
            .values()
            .filter(|m| m.user_id == user && m.role == WorkspaceRole::Owner)
            .filter(|m| {
                !state.memberships.values().any(|o| {
                    o.workspace_id == m.workspace_id
                        && o.role == WorkspaceRole::Owner
                        && o.user_id != user
                })
            })
            .map(|m| m.workspace_id.clone())
            .collect();
        let gone = |workspace: &String| sole_owned.contains(workspace);
        state.workspaces.retain(|id, _| !gone(id));
        state.memberships.retain(|(w, u), _| u != user && !gone(w));
        state
            .member_access
            .retain(|(w, u), _| u != user && !gone(w));
        state.agent_access.retain(|(w, _), _| !gone(w));
        state
            .invitations
            .retain(|(w, _), i| i.invited_by != user && !gone(w));
        state.defaults.retain(|u, w| u != user && !gone(w));
        Ok(sole_owned)
    }
}
