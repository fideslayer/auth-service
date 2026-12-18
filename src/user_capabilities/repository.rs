use std::sync::Arc;

use async_trait::async_trait;

use crate::{error::ServiceError, user_capabilities::UserCapabilityProfile};

#[async_trait]
pub trait UserCapabilityRepository: Send + Sync {
    async fn get_profile(&self, user_id: &str) -> Result<UserCapabilityProfile, ServiceError>;
    async fn replace_profile(
        &self,
        user_id: &str,
        profile: UserCapabilityProfile,
    ) -> Result<UserCapabilityProfile, ServiceError>;
    async fn delete_profile(&self, user_id: &str) -> Result<(), ServiceError>;
}

pub type DynUserCapabilityRepository = Arc<dyn UserCapabilityRepository>;
