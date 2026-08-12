use async_trait::async_trait;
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
        let requested_capabilities = sqlx::query_scalar::<_, String>(
            "SELECT capability FROM user_custom_agent_capabilities WHERE user_id = $1 ORDER BY capability",
        )
        .bind(user_id)
        .fetch_all(&self.pool)
        .await?
        .into_iter()
        .map(|capability| match capability.as_str() {
            "read" => Ok(CustomAgentCapability::Read),
            "write" => Ok(CustomAgentCapability::Write),
            _ => Err(ServiceError::Configuration(
                "stored custom agent capability is invalid".to_string(),
            )),
        })
        .collect::<Result<Vec<_>, _>>()?;
        Ok(UserCapabilityProfile {
            requested_capabilities,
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
        for capability in &profile.requested_capabilities {
            sqlx::query(
                "INSERT INTO user_custom_agent_capabilities (user_id, capability) VALUES ($1, $2)",
            )
            .bind(user_id)
            .bind(capability.as_str())
            .execute(&mut *transaction)
            .await?;
        }
        transaction.commit().await?;
        Ok(profile)
    }
}
