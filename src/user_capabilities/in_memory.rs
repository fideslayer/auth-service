use std::{collections::HashMap, sync::RwLock};

use async_trait::async_trait;

use crate::{
    error::ServiceError,
    user_capabilities::{UserCapabilityProfile, UserCapabilityRepository},
};

#[derive(Default)]
pub struct InMemoryUserCapabilityRepository {
    profiles: RwLock<HashMap<String, UserCapabilityProfile>>,
}

#[async_trait]
impl UserCapabilityRepository for InMemoryUserCapabilityRepository {
    async fn get_profile(&self, user_id: &str) -> Result<UserCapabilityProfile, ServiceError> {
        Ok(self
            .profiles
            .read()
            .expect("capability profile read lock")
            .get(user_id)
            .cloned()
            .unwrap_or(UserCapabilityProfile {
                requested_capabilities: Vec::new(),
            }))
    }

    async fn replace_profile(
        &self,
        user_id: &str,
        profile: UserCapabilityProfile,
    ) -> Result<UserCapabilityProfile, ServiceError> {
        self.profiles
            .write()
            .expect("capability profile write lock")
            .insert(user_id.to_string(), profile.clone());
        Ok(profile)
    }
}
