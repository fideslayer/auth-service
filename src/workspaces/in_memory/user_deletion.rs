use super::InMemoryWorkspaceRepository;
use crate::error::ServiceError;
use crate::workspaces::WorkspaceRole;

impl InMemoryWorkspaceRepository {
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
        state.principal_grants.retain(|(w, _, _), _| !gone(w));
        state
            .invitations
            .retain(|(w, _), i| i.invited_by != user && !gone(w));
        state.defaults.retain(|u, w| u != user && !gone(w));
        Ok(sole_owned)
    }
}
