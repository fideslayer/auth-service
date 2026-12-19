use std::sync::Arc;

use async_trait::async_trait;

use crate::{
    authorization::{
        grant_rules::{AgentAccess, MemberAccess},
        grants::Grant,
    },
    error::ServiceError,
};

use super::{
    CreateWorkspaceInput, ProvisionedWorkspace, UpdateWorkspaceInput, Workspace,
    WorkspaceInvitation, WorkspaceMembership, WorkspaceRole,
};

#[async_trait]
pub trait WorkspaceRepository: Send + Sync {
    async fn get_agent_access(
        &self,
        workspace_id: &str,
        agent_principal_id: &str,
    ) -> Result<Option<AgentAccess>, ServiceError>;
    /// The rows of an agent: `workspace_grants` with principal kind `agent`.
    async fn get_agent_grants(
        &self,
        workspace_id: &str,
        agent_principal_id: &str,
    ) -> Result<Vec<Grant>, ServiceError>;
    /// The rows of a workspace key: `workspace_grants` with principal kind `key`.
    async fn get_key_grants(
        &self,
        workspace_id: &str,
        key_principal_id: &str,
    ) -> Result<Vec<Grant>, ServiceError>;
    async fn get_member_access(
        &self,
        workspace_id: &str,
        user_id: &str,
    ) -> Result<Option<MemberAccess>, ServiceError>;
    async fn count_memberships(&self, workspace_id: &str) -> Result<usize, ServiceError>;
    async fn get_workspace(&self, workspace_id: &str) -> Result<Option<Workspace>, ServiceError>;
    async fn get_workspaces(
        &self,
        workspace_ids: &[String],
    ) -> Result<Vec<Workspace>, ServiceError>;
    async fn list_user_workspaces(&self, user_id: &str) -> Result<Vec<Workspace>, ServiceError>;
    async fn get_membership(
        &self,
        workspace_id: &str,
        user_id: &str,
    ) -> Result<Option<WorkspaceMembership>, ServiceError>;
    async fn list_memberships(
        &self,
        workspace_id: &str,
    ) -> Result<Vec<WorkspaceMembership>, ServiceError>;
    async fn upsert_membership(
        &self,
        membership: WorkspaceMembership,
    ) -> Result<WorkspaceMembership, ServiceError>;
    async fn update_membership(
        &self,
        workspace_id: &str,
        user_id: &str,
        role: WorkspaceRole,
    ) -> Result<Option<WorkspaceMembership>, ServiceError>;
    async fn delete_membership(
        &self,
        workspace_id: &str,
        user_id: &str,
    ) -> Result<Option<WorkspaceMembership>, ServiceError>;
    /// Stores the invitation. Returns `true` when it was newly created, `false` when an existing one was updated.
    async fn upsert_invitation(
        &self,
        invitation: WorkspaceInvitation,
    ) -> Result<bool, ServiceError>;
    /// Turns every pending invitation for `email` into a membership of `user_id`, skipping
    /// archived workspaces. Claimed invitations are deleted in the same atomic step.
    /// Returns the ids of the claimed workspaces, including ones the user already belonged to.
    async fn claim_invitations(
        &self,
        email: &str,
        user_id: &str,
    ) -> Result<Vec<String>, ServiceError>;
    /// Removes the user's memberships (their grants go with them), default-workspace link and
    /// sent invitations, and deletes every workspace where the user is the only owner.
    /// Returns the ids of the deleted workspaces.
    async fn delete_user(&self, user_id: &str) -> Result<Vec<String>, ServiceError>;
    async fn create_workspace(
        &self,
        input: CreateWorkspaceInput,
    ) -> Result<Workspace, ServiceError>;
    async fn delete_workspace(&self, workspace_id: &str) -> Result<(), ServiceError>;
    async fn get_default_workspace(&self, user_id: &str)
        -> Result<Option<Workspace>, ServiceError>;
    async fn provision_default_workspace(
        &self,
        input: CreateWorkspaceInput,
    ) -> Result<ProvisionedWorkspace, ServiceError>;
    async fn update_workspace(
        &self,
        workspace_id: &str,
        input: UpdateWorkspaceInput,
    ) -> Result<Option<Workspace>, ServiceError>;
    /// Sets or clears (`None`) the registry URL. Returns `None` when the workspace is missing or archived.
    async fn set_registry_url(
        &self,
        workspace_id: &str,
        registry_url: Option<String>,
    ) -> Result<Option<Workspace>, ServiceError>;
    async fn archive_workspace(
        &self,
        workspace_id: &str,
    ) -> Result<Option<Workspace>, ServiceError>;
}

pub type DynWorkspaceRepository = Arc<dyn WorkspaceRepository>;
