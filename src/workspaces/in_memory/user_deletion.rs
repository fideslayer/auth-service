use super::InMemoryWorkspaceRepository;
use crate::error::ServiceError;
use crate::workspaces::{SoleOwnedWorkspace, WorkspaceRole};

impl InMemoryWorkspaceRepository {
    pub(super) fn sole_owned_now(&self, user: &str) -> Vec<SoleOwnedWorkspace> {
        let state = self.state.read().unwrap();
        let mut owned: Vec<SoleOwnedWorkspace> = state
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
            .filter_map(|m| state.workspaces.get(&m.workspace_id))
            .map(|w| SoleOwnedWorkspace {
                id: w.id.clone(),
                registry_url: w.registry_url.clone(),
            })
            .collect();
        owned.sort_by(|a, b| a.id.cmp(&b.id));
        owned
    }

    pub(super) async fn delete_user(&self, user: &str) -> Result<Vec<String>, ServiceError> {
        let sole_owned: Vec<String> = self
            .sole_owned_now(user)
            .into_iter()
            .map(|w| w.id)
            .collect();
        let mut state = self.state.write().unwrap();
        let gone = |workspace: &String| sole_owned.contains(workspace);
        state.workspaces.retain(|id, _| !gone(id));
        state.memberships.retain(|(w, u), _| u != user && !gone(w));
        state
            .member_access
            .retain(|(w, u), _| u != user && !gone(w));
        state.agent_access.retain(|(w, _), _| !gone(w));
        state.principal_grants.retain(|(w, _, _), _| !gone(w));
        state
            .invitations
            .retain(|(w, _), i| i.invited_by != user && !gone(w));
        state.defaults.retain(|u, w| u != user && !gone(w));
        Ok(sole_owned)
    }
}
