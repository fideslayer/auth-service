mod create;
mod defaults;
mod invitations;
mod member_access;
mod memberships;
mod principal_grants;
mod queries;
use super::{
    CreateWorkspaceInput, ProvisionedWorkspace, UpdateWorkspaceInput, Workspace,
    WorkspaceInvitation, WorkspaceMembership, WorkspaceRepository, WorkspaceRole,
};
use crate::{
    authorization::{
        grant_rules::{AgentAccess, MemberAccess},
        grants::Grant,
    },
    config::Settings,
    error::ServiceError,
};
use async_trait::async_trait;
use queries::membership;
use sqlx::{postgres::PgPoolOptions, PgPool};
use uuid::Uuid;

pub struct PostgresWorkspaceRepository {
    pub(crate) pool: PgPool,
}
impl PostgresWorkspaceRepository {
    pub async fn connect(settings: &Settings) -> Result<Self, ServiceError> {
        let pool = PgPoolOptions::new().connect(&settings.database_url).await?;
        sqlx::migrate!("./migrations").run(&pool).await?;
        Ok(Self { pool })
    }
}
pub(super) fn generated_workspace_id() -> String {
    Uuid::new_v4().to_string()
}
#[async_trait]
impl WorkspaceRepository for PostgresWorkspaceRepository {
    async fn get_agent_access(
        &self,
        w: &str,
        a: &str,
    ) -> Result<Option<AgentAccess>, ServiceError> {
        member_access::get_agent_access(&self.pool, w, a).await
    }
    async fn get_agent_grants(&self, w: &str, a: &str) -> Result<Vec<Grant>, ServiceError> {
        principal_grants::get_principal_grants(&self.pool, w, "agent", a).await
    }
    async fn get_key_grants(&self, w: &str, k: &str) -> Result<Vec<Grant>, ServiceError> {
        principal_grants::get_principal_grants(&self.pool, w, "key", k).await
    }
    async fn get_member_access(
        &self,
        w: &str,
        u: &str,
    ) -> Result<Option<MemberAccess>, ServiceError> {
        member_access::get_member_access(&self.pool, w, u).await
    }
    async fn count_memberships(&self, w: &str) -> Result<usize, ServiceError> {
        member_access::count_memberships(&self.pool, w).await
    }
    async fn get_workspace(&self, id: &str) -> Result<Option<Workspace>, ServiceError> {
        queries::get_workspace(self, id).await
    }
    async fn get_workspaces(&self, ids: &[String]) -> Result<Vec<Workspace>, ServiceError> {
        queries::get_workspaces(self, ids).await
    }
    async fn list_user_workspaces(&self, u: &str) -> Result<Vec<Workspace>, ServiceError> {
        sqlx::query_as::<_,queries::WorkspaceRow>("SELECT w.id,w.name,w.created_by,w.archived_at,w.created_at,w.updated_at,w.registry_url FROM workspace_memberships m JOIN workspaces w ON w.id=m.workspace_id WHERE m.user_id=$1 AND w.archived_at IS NULL ORDER BY w.created_at").bind(u).fetch_all(&self.pool).await.map(|r|r.into_iter().map(Workspace::from).collect()).map_err(ServiceError::from)
    }
    async fn get_membership(
        &self,
        w: &str,
        u: &str,
    ) -> Result<Option<WorkspaceMembership>, ServiceError> {
        memberships::get_membership(&self.pool, w, u).await
    }
    async fn list_memberships(&self, w: &str) -> Result<Vec<WorkspaceMembership>, ServiceError> {
        sqlx::query_as::<_,(String,String,String)>("SELECT workspace_id,user_id,role FROM workspace_memberships WHERE workspace_id=$1 ORDER BY user_id").bind(w).fetch_all(&self.pool).await.map(|r|r.into_iter().map(membership).collect()).map_err(ServiceError::from)
    }
    async fn upsert_membership(
        &self,
        m: WorkspaceMembership,
    ) -> Result<WorkspaceMembership, ServiceError> {
        memberships::upsert_membership(&self.pool, m).await
    }
    async fn update_membership(
        &self,
        w: &str,
        u: &str,
        r: WorkspaceRole,
    ) -> Result<Option<WorkspaceMembership>, ServiceError> {
        memberships::update_membership(&self.pool, w, u, r).await
    }
    async fn delete_membership(
        &self,
        w: &str,
        u: &str,
    ) -> Result<Option<WorkspaceMembership>, ServiceError> {
        memberships::delete_membership(&self.pool, w, u).await
    }
    async fn delete_user(&self, u: &str) -> Result<Vec<String>, ServiceError> {
        memberships::delete_user(&self.pool, u).await
    }
    async fn upsert_invitation(&self, i: WorkspaceInvitation) -> Result<bool, ServiceError> {
        invitations::upsert_invitation(&self.pool, i).await
    }
    async fn claim_invitations(
        &self,
        email: &str,
        user_id: &str,
    ) -> Result<Vec<String>, ServiceError> {
        invitations::claim_invitations(&self.pool, email, user_id).await
    }
    async fn create_workspace(
        &self,
        input: CreateWorkspaceInput,
    ) -> Result<Workspace, ServiceError> {
        create::create_workspace(&self.pool, input).await
    }
    async fn delete_workspace(&self, id: &str) -> Result<(), ServiceError> {
        queries::delete_workspace(self, id).await
    }
    async fn get_default_workspace(
        &self,
        user_id: &str,
    ) -> Result<Option<Workspace>, ServiceError> {
        defaults::get_default_workspace(&self.pool, user_id).await
    }
    async fn provision_default_workspace(
        &self,
        input: CreateWorkspaceInput,
    ) -> Result<ProvisionedWorkspace, ServiceError> {
        defaults::provision_default_workspace(self, input).await
    }
    async fn update_workspace(
        &self,
        id: &str,
        input: UpdateWorkspaceInput,
    ) -> Result<Option<Workspace>, ServiceError> {
        queries::update_workspace(self, id, input).await
    }
    async fn set_registry_url(
        &self,
        id: &str,
        registry_url: Option<String>,
    ) -> Result<Option<Workspace>, ServiceError> {
        queries::set_registry_url(self, id, registry_url).await
    }
    async fn archive_workspace(&self, id: &str) -> Result<Option<Workspace>, ServiceError> {
        queries::archive_workspace(self, id).await
    }
}
