use std::sync::Arc;

use reqwest::Client;

use crate::{
    auth, config::Settings, error::ServiceError, user_capabilities::DynUserCapabilityRepository,
    workspaces::DynWorkspaceRepository,
};

#[derive(Clone)]
pub(crate) struct AppState {
    pub(crate) settings: Arc<Settings>,
    pub(crate) client: Client,
    pub(crate) cache: auth::JwksCache,
    pub(crate) github_cache: auth::JwksCache,
    pub(crate) workspace_repository: DynWorkspaceRepository,
    pub(crate) user_capability_repository: DynUserCapabilityRepository,
}

impl AppState {
    pub(crate) async fn authenticate(
        &self,
        headers: &axum::http::HeaderMap,
    ) -> Result<auth::AuthenticatedPrincipal, ServiceError> {
        auth::verify_bearer(headers, &self.client, &self.settings, &self.cache).await
    }
}
