use std::sync::Arc;

#[cfg(test)]
use std::{collections::HashMap, sync::RwLock};

use async_trait::async_trait;
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use sqlx::{postgres::PgPoolOptions, PgPool};
use utoipa::ToSchema;
use uuid::Uuid;

use crate::{config::Settings, error::ServiceError};

pub(crate) mod validation;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum WorkspaceRole {
    Owner,
    Member,
}

impl WorkspaceRole {
    pub(crate) fn as_str(self) -> &'static str {
        match self {
            Self::Owner => "owner",
            Self::Member => "member",
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct Workspace {
    pub id: String,
    pub name: String,
    pub created_by: String,
    pub archived_at: Option<DateTime<Utc>>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct WorkspaceMembership {
    pub workspace_id: String,
    pub user_id: String,
    pub role: WorkspaceRole,
}

#[derive(Debug, Clone)]
pub struct CreateWorkspaceInput {
    pub name: String,
    pub created_by: String,
}

#[derive(Debug, Clone)]
pub struct UpdateWorkspaceInput {
    pub name: String,
}

#[derive(Debug, Clone)]
pub struct ProvisionedWorkspace {
    pub workspace: Workspace,
    pub created: bool,
}

#[async_trait]
pub trait WorkspaceRepository: Send + Sync {
    async fn get_workspace(&self, workspace_id: &str) -> Result<Option<Workspace>, ServiceError>;
    async fn get_workspaces(
        &self,
        workspace_ids: &[String],
    ) -> Result<Vec<Workspace>, ServiceError>;
    async fn create_workspace(
        &self,
        input: CreateWorkspaceInput,
    ) -> Result<Workspace, ServiceError>;
    async fn delete_workspace(&self, workspace_id: &str) -> Result<(), ServiceError>;
    async fn provision_default_workspace(
        &self,
        input: CreateWorkspaceInput,
    ) -> Result<ProvisionedWorkspace, ServiceError>;
    async fn update_workspace(
        &self,
        workspace_id: &str,
        input: UpdateWorkspaceInput,
    ) -> Result<Option<Workspace>, ServiceError>;
    async fn archive_workspace(
        &self,
        workspace_id: &str,
    ) -> Result<Option<Workspace>, ServiceError>;
}

pub type DynWorkspaceRepository = Arc<dyn WorkspaceRepository>;

pub struct PostgresWorkspaceRepository {
    pool: PgPool,
}

impl PostgresWorkspaceRepository {
    pub async fn connect(settings: &Settings) -> Result<Self, ServiceError> {
        let pool = PgPoolOptions::new().connect(&settings.database_url).await?;
        sqlx::migrate!("./migrations").run(&pool).await?;
        Ok(Self { pool })
    }
}

#[derive(sqlx::FromRow)]
struct WorkspaceRow {
    id: String,
    name: String,
    created_by: String,
    archived_at: Option<DateTime<Utc>>,
    created_at: DateTime<Utc>,
    updated_at: DateTime<Utc>,
}

impl From<WorkspaceRow> for Workspace {
    fn from(value: WorkspaceRow) -> Self {
        Self {
            id: value.id,
            name: value.name,
            created_by: value.created_by,
            archived_at: value.archived_at,
            created_at: value.created_at,
            updated_at: value.updated_at,
        }
    }
}

fn generated_workspace_id() -> String {
    format!("ws_{}", Uuid::new_v4())
}

#[async_trait]
impl WorkspaceRepository for PostgresWorkspaceRepository {
    async fn get_workspace(&self, workspace_id: &str) -> Result<Option<Workspace>, ServiceError> {
        sqlx::query_as::<_, WorkspaceRow>(
            "SELECT id, name, created_by, archived_at, created_at, updated_at FROM workspaces WHERE id = $1",
        )
        .bind(workspace_id)
        .fetch_optional(&self.pool)
        .await
        .map(|row| row.map(Workspace::from))
        .map_err(ServiceError::from)
    }

    async fn get_workspaces(
        &self,
        workspace_ids: &[String],
    ) -> Result<Vec<Workspace>, ServiceError> {
        if workspace_ids.is_empty() {
            return Ok(Vec::new());
        }
        sqlx::query_as::<_, WorkspaceRow>(
            "SELECT id, name, created_by, archived_at, created_at, updated_at FROM workspaces WHERE id = ANY($1) ORDER BY created_at ASC",
        )
        .bind(workspace_ids)
        .fetch_all(&self.pool)
        .await
        .map(|rows| rows.into_iter().map(Workspace::from).collect())
        .map_err(ServiceError::from)
    }

    async fn create_workspace(
        &self,
        input: CreateWorkspaceInput,
    ) -> Result<Workspace, ServiceError> {
        let id = generated_workspace_id();
        sqlx::query_as::<_, WorkspaceRow>(
            "INSERT INTO workspaces (id, name, created_by) VALUES ($1, $2, $3) RETURNING id, name, created_by, archived_at, created_at, updated_at",
        )
        .bind(id)
        .bind(input.name)
        .bind(input.created_by)
        .fetch_one(&self.pool)
        .await
        .map(Workspace::from)
        .map_err(ServiceError::from)
    }

    async fn delete_workspace(&self, workspace_id: &str) -> Result<(), ServiceError> {
        sqlx::query("DELETE FROM workspaces WHERE id = $1")
            .bind(workspace_id)
            .execute(&self.pool)
            .await?;
        Ok(())
    }

    async fn provision_default_workspace(
        &self,
        input: CreateWorkspaceInput,
    ) -> Result<ProvisionedWorkspace, ServiceError> {
        let mut tx = self.pool.begin().await?;
        if let Some(row) = sqlx::query_as::<_, WorkspaceRow>(
            "SELECT w.id, w.name, w.created_by, w.archived_at, w.created_at, w.updated_at FROM user_default_workspaces d JOIN workspaces w ON w.id = d.workspace_id WHERE d.user_id = $1 FOR UPDATE",
        )
        .bind(&input.created_by)
        .fetch_optional(&mut *tx)
        .await?
        {
            tx.commit().await?;
            return Ok(ProvisionedWorkspace { workspace: row.into(), created: false });
        }

        let id = generated_workspace_id();
        let row = sqlx::query_as::<_, WorkspaceRow>(
            "INSERT INTO workspaces (id, name, created_by) VALUES ($1, $2, $3) RETURNING id, name, created_by, archived_at, created_at, updated_at",
        )
        .bind(&id)
        .bind(&input.name)
        .bind(&input.created_by)
        .fetch_one(&mut *tx)
        .await?;
        let inserted = sqlx::query(
            "INSERT INTO user_default_workspaces (user_id, workspace_id) VALUES ($1, $2) ON CONFLICT (user_id) DO NOTHING",
        )
        .bind(&input.created_by)
        .bind(&id)
        .execute(&mut *tx)
        .await?;
        if inserted.rows_affected() == 1 {
            tx.commit().await?;
            return Ok(ProvisionedWorkspace {
                workspace: row.into(),
                created: true,
            });
        }
        let existing = sqlx::query_as::<_, WorkspaceRow>(
            "SELECT w.id, w.name, w.created_by, w.archived_at, w.created_at, w.updated_at FROM user_default_workspaces d JOIN workspaces w ON w.id = d.workspace_id WHERE d.user_id = $1",
        )
        .bind(&input.created_by)
        .fetch_one(&mut *tx)
        .await?;
        tx.commit().await?;
        Ok(ProvisionedWorkspace {
            workspace: existing.into(),
            created: false,
        })
    }

    async fn update_workspace(
        &self,
        workspace_id: &str,
        input: UpdateWorkspaceInput,
    ) -> Result<Option<Workspace>, ServiceError> {
        sqlx::query_as::<_, WorkspaceRow>(
            "UPDATE workspaces SET name = $2, updated_at = NOW() WHERE id = $1 AND archived_at IS NULL RETURNING id, name, created_by, archived_at, created_at, updated_at",
        )
        .bind(workspace_id)
        .bind(input.name)
        .fetch_optional(&self.pool)
        .await
        .map(|row| row.map(Workspace::from))
        .map_err(ServiceError::from)
    }

    async fn archive_workspace(
        &self,
        workspace_id: &str,
    ) -> Result<Option<Workspace>, ServiceError> {
        sqlx::query_as::<_, WorkspaceRow>(
            "UPDATE workspaces SET archived_at = COALESCE(archived_at, NOW()), updated_at = NOW() WHERE id = $1 RETURNING id, name, created_by, archived_at, created_at, updated_at",
        )
        .bind(workspace_id)
        .fetch_optional(&self.pool)
        .await
        .map(|row| row.map(Workspace::from))
        .map_err(ServiceError::from)
    }
}

#[cfg(test)]
#[derive(Default)]
pub struct InMemoryWorkspaceRepository {
    state: RwLock<InMemoryWorkspaceState>,
}

#[cfg(test)]
#[derive(Default)]
struct InMemoryWorkspaceState {
    workspaces: HashMap<String, Workspace>,
    defaults: HashMap<String, String>,
}

#[cfg(test)]
impl InMemoryWorkspaceRepository {
    pub fn new() -> Self {
        Self::default()
    }
    pub fn seed_workspace(&self, workspace: Workspace) {
        self.state
            .write()
            .expect("workspace state write lock")
            .workspaces
            .insert(workspace.id.clone(), workspace);
    }
}

#[cfg(test)]
#[async_trait]
impl WorkspaceRepository for InMemoryWorkspaceRepository {
    async fn get_workspace(&self, workspace_id: &str) -> Result<Option<Workspace>, ServiceError> {
        Ok(self
            .state
            .read()
            .expect("workspace state read lock")
            .workspaces
            .get(workspace_id)
            .cloned())
    }

    async fn get_workspaces(
        &self,
        workspace_ids: &[String],
    ) -> Result<Vec<Workspace>, ServiceError> {
        let state = self.state.read().expect("workspace state read lock");
        Ok(workspace_ids
            .iter()
            .filter_map(|id| state.workspaces.get(id).cloned())
            .collect())
    }

    async fn create_workspace(
        &self,
        input: CreateWorkspaceInput,
    ) -> Result<Workspace, ServiceError> {
        let id = generated_workspace_id();
        let now = Utc::now();
        let workspace = Workspace {
            id: id.clone(),
            name: input.name,
            created_by: input.created_by,
            archived_at: None,
            created_at: now,
            updated_at: now,
        };
        self.state
            .write()
            .expect("workspace state write lock")
            .workspaces
            .insert(id, workspace.clone());
        Ok(workspace)
    }

    async fn delete_workspace(&self, workspace_id: &str) -> Result<(), ServiceError> {
        self.state
            .write()
            .expect("workspace state write lock")
            .workspaces
            .remove(workspace_id);
        Ok(())
    }

    async fn provision_default_workspace(
        &self,
        input: CreateWorkspaceInput,
    ) -> Result<ProvisionedWorkspace, ServiceError> {
        let mut state = self.state.write().expect("workspace state write lock");
        if let Some(id) = state.defaults.get(&input.created_by) {
            return Ok(ProvisionedWorkspace {
                workspace: state.workspaces.get(id).expect("mapped workspace").clone(),
                created: false,
            });
        }
        let id = generated_workspace_id();
        let now = Utc::now();
        let workspace = Workspace {
            id: id.clone(),
            name: input.name,
            created_by: input.created_by.clone(),
            archived_at: None,
            created_at: now,
            updated_at: now,
        };
        state.workspaces.insert(id.clone(), workspace.clone());
        state.defaults.insert(input.created_by, id);
        Ok(ProvisionedWorkspace {
            workspace,
            created: true,
        })
    }

    async fn update_workspace(
        &self,
        workspace_id: &str,
        input: UpdateWorkspaceInput,
    ) -> Result<Option<Workspace>, ServiceError> {
        let mut state = self.state.write().expect("workspace state write lock");
        let Some(workspace) = state.workspaces.get_mut(workspace_id) else {
            return Ok(None);
        };
        if workspace.archived_at.is_some() {
            return Ok(None);
        }
        workspace.name = input.name;
        workspace.updated_at = Utc::now();
        Ok(Some(workspace.clone()))
    }

    async fn archive_workspace(
        &self,
        workspace_id: &str,
    ) -> Result<Option<Workspace>, ServiceError> {
        let mut state = self.state.write().expect("workspace state write lock");
        let Some(workspace) = state.workspaces.get_mut(workspace_id) else {
            return Ok(None);
        };
        if workspace.archived_at.is_none() {
            workspace.archived_at = Some(Utc::now());
            workspace.updated_at = Utc::now();
        }
        Ok(Some(workspace.clone()))
    }
}
