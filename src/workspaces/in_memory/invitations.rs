use super::InMemoryWorkspaceRepository;
use crate::error::ServiceError;
use crate::workspaces::{WorkspaceInvitation, WorkspaceMembership};

impl InMemoryWorkspaceRepository {
    pub(super) async fn upsert_invitation_inner(
        &self,
        invitation: WorkspaceInvitation,
    ) -> Result<bool, ServiceError> {
        let key = (invitation.workspace_id.clone(), invitation.email.clone());
        let previous = self
            .state
            .write()
            .unwrap()
            .invitations
            .insert(key, invitation);
        Ok(previous.is_none())
    }

    pub(super) async fn claim_invitations_inner(
        &self,
        email: &str,
        user_id: &str,
    ) -> Result<Vec<String>, ServiceError> {
        let mut state = self.state.write().unwrap();
        let claimable: Vec<WorkspaceInvitation> = state
            .invitations
            .values()
            .filter(|invitation| {
                // Expiry is not enforced in this release, same as the Postgres store.
                invitation.email == email
                    && state
                        .workspaces
                        .get(&invitation.workspace_id)
                        .is_some_and(|workspace| workspace.archived_at.is_none())
            })
            .cloned()
            .collect();
        let mut claimed = Vec::new();
        for invitation in claimable {
            claimed.push(invitation.workspace_id.clone());
            state
                .invitations
                .remove(&(invitation.workspace_id.clone(), invitation.email.clone()));
            // An existing membership wins, so a claimed invite never demotes an owner.
            state
                .memberships
                .entry((invitation.workspace_id.clone(), user_id.to_string()))
                .or_insert_with(|| WorkspaceMembership {
                    workspace_id: invitation.workspace_id,
                    user_id: user_id.to_string(),
                    role: invitation.role,
                });
        }
        Ok(claimed)
    }
}
