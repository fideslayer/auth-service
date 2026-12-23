use async_trait::async_trait;
use jiff::Timestamp;
use sqlx::types::time::OffsetDateTime;
use sqlx::PgPool;

use crate::timestamps::{offset_from, timestamp_from};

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
        let rows = sqlx::query_as::<_, (String, OffsetDateTime)>(
            "SELECT capability, profile.updated_at
             FROM user_custom_agent_capabilities capability
             JOIN user_custom_agent_capability_profiles profile ON profile.user_id = capability.user_id
             WHERE capability.user_id = $1
             ORDER BY capability.capability",
        )
        .bind(user_id)
        .fetch_all(&self.pool)
        .await?;
        let updated_at = rows
            .first()
            .map(|(_, updated_at)| timestamp_from(*updated_at))
            .transpose()?;
        let requested_capabilities = rows
            .into_iter()
            .map(|(capability, _)| match capability.as_str() {
                "read" => Ok(CustomAgentCapability::Read),
                "write" => Ok(CustomAgentCapability::Write),
                _ => Err(ServiceError::Configuration(
                    "stored custom agent capability is invalid".to_string(),
                )),
            })
            .collect::<Result<Vec<_>, _>>()?;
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
        let updated_at = Timestamp::now();
        sqlx::query(
            "INSERT INTO user_custom_agent_capability_profiles (user_id, updated_at)
             VALUES ($1, $2)
             ON CONFLICT (user_id) DO UPDATE SET updated_at = EXCLUDED.updated_at",
        )
        .bind(user_id)
        .bind(offset_from(updated_at)?)
        .execute(&mut *transaction)
        .await?;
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
        Ok(UserCapabilityProfile {
            updated_at: Some(updated_at),
            ..profile
        })
    }

    async fn delete_profile(&self, user_id: &str) -> Result<(), ServiceError> {
        // The capability rows cascade from the profile row.
        sqlx::query("DELETE FROM user_custom_agent_capability_profiles WHERE user_id = $1")
            .bind(user_id)
            .execute(&self.pool)
            .await?;
        Ok(())
    }
}
