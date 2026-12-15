mod defaults;
mod invitations;
mod member_access;
mod queries;
use super::{
    CreateWorkspaceInput, ProvisionedWorkspace, UpdateWorkspaceInput, Workspace,
    WorkspaceInvitation, WorkspaceMembership, WorkspaceRepository, WorkspaceRole,
};
use crate::{
    authorization::grant_rules::{AgentAccess, MemberAccess},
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
        sqlx::query_as::<_,queries::WorkspaceRow>("SELECT w.id,w.name,w.created_by,w.archived_at,w.created_at,w.updated_at FROM workspace_memberships m JOIN workspaces w ON w.id=m.workspace_id WHERE m.user_id=$1 AND w.archived_at IS NULL ORDER BY w.created_at").bind(u).fetch_all(&self.pool).await.map(|r|r.into_iter().map(Workspace::from).collect()).map_err(ServiceError::from)
    }
    async fn get_membership(
        &self,
        w: &str,
        u: &str,
    ) -> Result<Option<WorkspaceMembership>, ServiceError> {
        sqlx::query_as::<_,(String,String,String)>("SELECT workspace_id,user_id,role FROM workspace_memberships WHERE workspace_id=$1 AND user_id=$2").bind(w).bind(u).fetch_optional(&self.pool).await.map(|r|r.map(membership)).map_err(ServiceError::from)
    }
    async fn list_memberships(&self, w: &str) -> Result<Vec<WorkspaceMembership>, ServiceError> {
        sqlx::query_as::<_,(String,String,String)>("SELECT workspace_id,user_id,role FROM workspace_memberships WHERE workspace_id=$1 ORDER BY user_id").bind(w).fetch_all(&self.pool).await.map(|r|r.into_iter().map(membership).collect()).map_err(ServiceError::from)
    }
    async fn upsert_membership(
        &self,
        m: WorkspaceMembership,
    ) -> Result<WorkspaceMembership, ServiceError> {
        sqlx::query("INSERT INTO workspace_memberships(workspace_id,user_id,role) VALUES($1,$2,$3) ON CONFLICT(workspace_id,user_id) DO UPDATE SET role=EXCLUDED.role,updated_at=NOW()").bind(&m.workspace_id).bind(&m.user_id).bind(m.role.as_str()).execute(&self.pool).await?;
        Ok(m)
    }
    async fn update_membership(
        &self,
        w: &str,
        u: &str,
        r: WorkspaceRole,
    ) -> Result<Option<WorkspaceMembership>, ServiceError> {
        if self.get_membership(w, u).await?.is_none() {
            return Ok(None);
        };
        self.upsert_membership(WorkspaceMembership {
            workspace_id: w.into(),
            user_id: u.into(),
            role: r,
        })
        .await
        .map(Some)
    }
    async fn delete_membership(
        &self,
        w: &str,
        u: &str,
    ) -> Result<Option<WorkspaceMembership>, ServiceError> {
        let m = self.get_membership(w, u).await?;
        if m.is_some() {
            sqlx::query("DELETE FROM workspace_memberships WHERE workspace_id=$1 AND user_id=$2")
                .bind(w)
                .bind(u)
                .execute(&self.pool)
                .await?;
        }
        Ok(m)
    }
    async fn upsert_invitation(&self, i: WorkspaceInvitation) -> Result<(), ServiceError> {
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
        let mut tx = self.pool.begin().await?;
        let id = generated_workspace_id();
        let row=sqlx::query_as::<_,queries::WorkspaceRow>("INSERT INTO workspaces(id,name,created_by) VALUES($1,$2,$3) RETURNING id,name,created_by,archived_at,created_at,updated_at").bind(&id).bind(&input.name).bind(&input.created_by).fetch_one(&mut *tx).await?;
        sqlx::query(
            "INSERT INTO workspace_memberships(workspace_id,user_id,role) VALUES($1,$2,$3)",
        )
        .bind(&id)
        .bind(&input.created_by)
        .bind("owner")
        .execute(&mut *tx)
        .await?;
        tx.commit().await?;
        Ok(Workspace::from(row))
    }
    async fn delete_workspace(&self, id: &str) -> Result<(), ServiceError> {
        queries::delete_workspace(self, id).await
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
    async fn archive_workspace(&self, id: &str) -> Result<Option<Workspace>, ServiceError> {
        queries::archive_workspace(self, id).await
    }
}
