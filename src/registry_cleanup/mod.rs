//! Deletes the hosted registry data of the workspaces that account deletion is about to remove
//! (SOC 2 C1.2).
//!
//! The registry asks Auth Service whether the token holder may delete the workspace, so this
//! runs BEFORE the local rows go. Only workspaces on the hosted registry are called. A workspace
//! with its own registry URL belongs to the customer, so that registry is never called.

#[cfg(test)]
mod failure_tests;
mod hosted_delete;
#[cfg(test)]
mod mock_registry;
#[cfg(test)]
mod tests;

use std::time::Duration;

use reqwest::Client;
use tracing::{error, info};

use crate::{
    api::registry_token::signing::RegistryTokenSettings, error::ServiceError,
    workspaces::SoleOwnedWorkspace,
};
use hosted_delete::delete_hosted;

const RETRY_DELAY: Duration = Duration::from_millis(500);

/// Deletes the hosted registry data of each workspace, stopping at the first one that fails after
/// its retries. The caller must then abort the account deletion: nothing local is deleted yet, so
/// the user can retry, and the registry call stays authorized.
pub(crate) async fn delete_registry_data(
    client: &Client,
    user_id: &str,
    workspaces: &[SoleOwnedWorkspace],
) -> Result<(), ServiceError> {
    let (customer, hosted): (Vec<_>, Vec<_>) =
        workspaces.iter().partition(|w| w.registry_url.is_some());
    for workspace in customer {
        info!(
            workspace_id = %workspace.id,
            "customer registry not called: the customer runs that registry"
        );
    }
    if hosted.is_empty() {
        return Ok(());
    }
    let Some(settings) = RegistryTokenSettings::from_env()? else {
        for workspace in hosted {
            info!(
                workspace_id = %workspace.id,
                "hosted registry data kept: REGISTRY_TOKEN_SIGNING_KEY is not configured"
            );
        }
        return Ok(());
    };
    delete_with_settings(client, &settings, user_id, &hosted, RETRY_DELAY).await
}

/// Runs the cleanup with the given settings and retry delay.
async fn delete_with_settings(
    client: &Client,
    settings: &RegistryTokenSettings,
    user_id: &str,
    hosted: &[&SoleOwnedWorkspace],
    retry_delay: Duration,
) -> Result<(), ServiceError> {
    for workspace in hosted {
        if let Err(reason) =
            delete_hosted(client, settings, user_id, &workspace.id, retry_delay).await
        {
            error!(workspace_id = %workspace.id, %reason, "registry_delete_failed");
            return Err(ServiceError::Upstream(format!(
                "registry data of workspace {} was not deleted",
                workspace.id
            )));
        }
    }
    Ok(())
}
