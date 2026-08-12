use async_trait::async_trait;
use chrono::{DateTime, Utc};
use sqlx::PgPool;

use crate::{
    error::ServiceError,
    user_capabilities::{CustomAgentCapability, UserCapabilityProfile, UserCapabilityRepository},
};

pub struct PostgresUserCapabilityRepository {
    pool: PgPool,
}

impl PostgresUserCapabilityRepository {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }
}

#[async_trait]
impl UserCapabilityRepository for PostgresUserCapabilityRepository {
    async fn get_profile(&self, user_id: &str) -> Result<UserCapabilityProfile, ServiceError> {
        let rows = sqlx::query_as::<_, (String, DateTime<Utc>)>(
            "SELECT capability, created_at FROM user_custom_agent_capabilities WHERE user_id = $1 ORDER BY capability",
        )
        .bind(user_id)
        .fetch_all(&self.pool)
        .await?
        .into_iter()
        .map(|(capability, _)| match capability.as_str() {
            "read" => Ok(CustomAgentCapability::Read),
            "write" => Ok(CustomAgentCapability::Write),
            _ => Err(ServiceError::Configuration(
                "stored custom agent capability is invalid".to_string(),
            )),
        })
        .collect::<Result<Vec<_>, _>>()?;
        let requested_capabilities = rows;
        let updated_at = sqlx::query_scalar::<_, Option<DateTime<Utc>>>(
            "SELECT MAX(created_at) FROM user_custom_agent_capabilities WHERE user_id = $1",
        )
        .bind(user_id)
        .fetch_one(&self.pool)
        .await?;
        Ok(UserCapabilityProfile {
            requested_capabilities,
            updated_at,
        })
    }

    async fn replace_profile(
        &self,
        user_id: &str,
        profile: UserCapabilityProfile,
    ) -> Result<UserCapabilityProfile, ServiceError> {
        let mut transaction = self.pool.begin().await?;
        sqlx::query("DELETE FROM user_custom_agent_capabilities WHERE user_id = $1")
            .bind(user_id)
            .execute(&mut *transaction)
            .await?;
        let updated_at = Utc::now();
        for capability in &profile.requested_capabilities {
            sqlx::query(
                "INSERT INTO user_custom_agent_capabilities (user_id, capability, created_at) VALUES ($1, $2, $3)",
            )
            .bind(user_id)
            .bind(capability.as_str())
            .bind(updated_at)
            .execute(&mut *transaction)
            .await?;
        }
        transaction.commit().await?;
        Ok(UserCapabilityProfile {
            updated_at: Some(updated_at),
            ..profile
        })
    }
}
