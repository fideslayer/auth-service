mod defaults;
mod queries;

use async_trait::async_trait;
use sqlx::{postgres::PgPoolOptions, PgPool};
use uuid::Uuid;

use crate::{config::Settings, error::ServiceError};

use super::{
    CreateWorkspaceInput, ProvisionedWorkspace, UpdateWorkspaceInput, Workspace,
    WorkspaceRepository,
};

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
    format!("ws_{}", Uuid::new_v4())
}

#[async_trait]
impl WorkspaceRepository for PostgresWorkspaceRepository {
    async fn get_workspace(&self, workspace_id: &str) -> Result<Option<Workspace>, ServiceError> {
        queries::get_workspace(self, workspace_id).await
    }

    async fn get_workspaces(
        &self,
        workspace_ids: &[String],
    ) -> Result<Vec<Workspace>, ServiceError> {
        queries::get_workspaces(self, workspace_ids).await
    }

    async fn create_workspace(
        &self,
        input: CreateWorkspaceInput,
    ) -> Result<Workspace, ServiceError> {
        queries::create_workspace(self, input).await
    }

    async fn delete_workspace(&self, workspace_id: &str) -> Result<(), ServiceError> {
        queries::delete_workspace(self, workspace_id).await
    }

    async fn provision_default_workspace(
        &self,
        input: CreateWorkspaceInput,
    ) -> Result<ProvisionedWorkspace, ServiceError> {
        defaults::provision_default_workspace(self, input).await
    }

    async fn update_workspace(
        &self,
        workspace_id: &str,
        input: UpdateWorkspaceInput,
    ) -> Result<Option<Workspace>, ServiceError> {
        queries::update_workspace(self, workspace_id, input).await
    }

    async fn archive_workspace(
        &self,
        workspace_id: &str,
    ) -> Result<Option<Workspace>, ServiceError> {
        queries::archive_workspace(self, workspace_id).await
    }
}
