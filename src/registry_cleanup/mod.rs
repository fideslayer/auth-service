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

use std::{sync::Arc, time::Duration};

use reqwest::Client;
use tokio::task::JoinSet;
use tracing::{error, info, Instrument};

use crate::{
    api::registry_token::signing::RegistryTokenSettings, outbound::upstream,
    workspaces::SoleOwnedWorkspace,
};
use hosted_delete::delete_hosted;

const RETRY_DELAY: Duration = Duration::from_millis(500);
/// Workspaces deleted at once. Bounds the load on the hosted registry for a user with many workspaces.
const MAX_PARALLEL_DELETES: usize = 8;

/// Deletes the hosted registry data of each workspace. A workspace that still fails after its
/// retries is logged as `registry_delete_failed` with its id, so an operator can retry by hand,
/// and the next workspace is tried. Nothing here can fail the account deletion: a registry outage
/// must not block it.
pub(crate) async fn delete_registry_data(
    client: &Client,
    user_id: &str,
    workspaces: &[SoleOwnedWorkspace],
) {
    let (customer, hosted): (Vec<_>, Vec<_>) =
        workspaces.iter().partition(|w| w.registry_url.is_some());
    for workspace in customer {
        info!(
            workspace_id = %workspace.id,
            "customer registry not called: the customer runs that registry"
        );
    }
    if hosted.is_empty() {
        return;
    }
    let settings = match RegistryTokenSettings::from_env() {
        Ok(Some(settings)) => settings,
        Ok(None) => {
            for workspace in hosted {
                info!(
                    workspace_id = %workspace.id,
                    "hosted registry data kept: REGISTRY_TOKEN_SIGNING_KEY is not configured"
                );
            }
            return;
        }
        Err(err) => {
            for workspace in hosted {
                error!(
                    workspace_id = %workspace.id,
                    %err,
                    "hosted registry data kept: the registry token settings are invalid"
                );
            }
            return;
        }
    };
    delete_with_settings(client, Arc::new(settings), user_id, &hosted, RETRY_DELAY).await;
}

/// Runs the cleanup with the given settings and retry delay. Every workspace is tried, up to
/// `MAX_PARALLEL_DELETES` at once, so the request waits for one chunk, not for each workspace in turn.
async fn delete_with_settings(
    client: &Client,
    settings: Arc<RegistryTokenSettings>,
    user_id: &str,
    hosted: &[&SoleOwnedWorkspace],
    retry_delay: Duration,
) {
    for chunk in hosted.chunks(MAX_PARALLEL_DELETES) {
        let mut tasks = JoinSet::new();
        for workspace in chunk {
            let (client, settings) = (client.clone(), settings.clone());
            let (user_id, workspace_id) = (user_id.to_owned(), workspace.id.clone());
            tasks.spawn(
                async move {
                    if let Err(reason) =
                        delete_hosted(&client, &settings, &user_id, &workspace_id, retry_delay)
                            .await
                    {
                        error!(
                            workspace_id = %workspace_id,
                            upstream = upstream::REGISTRY_DELETE,
                            %reason,
                            "registry_delete_failed"
                        );
                    }
                }
                .instrument(tracing::Span::current()),
            );
        }
        while tasks.join_next().await.is_some() {}
    }
}
