//! The `DELETE` call to the hosted registry, with the user's registry token and bounded retries.

use std::time::Duration;

use opentelemetry::global;
use opentelemetry_http::HeaderInjector;
use percent_encoding::{utf8_percent_encode, AsciiSet, NON_ALPHANUMERIC};
use reqwest::{Client, StatusCode};
use tracing::{info, warn};
use tracing_opentelemetry::OpenTelemetrySpanExt;

use crate::{
    api::registry_token::signing::{sign, RegistryTokenSettings},
    outbound::{upstream, OutboundError},
};

const ATTEMPTS: u32 = 3;
const REQUEST_TIMEOUT: Duration = Duration::from_secs(5);
/// Everything except RFC 3986 unreserved characters (`A-Z a-z 0-9 - . _ ~`).
const PATH_SEGMENT: &AsciiSet = &NON_ALPHANUMERIC
    .remove(b'-')
    .remove(b'.')
    .remove(b'_')
    .remove(b'~');

/// Why one attempt failed, and whether another attempt can help.
struct Failure {
    reason: String,
    retryable: bool,
}

/// Deletes the registry data of one workspace, retrying transient failures. The token is the
/// ordinary registry token of `user_id` for that workspace: the registry asks Auth Service whether
/// that user may delete it, so the user's rows must still exist. Returns the last failure.
pub(super) async fn delete_hosted(
    client: &Client,
    settings: &RegistryTokenSettings,
    user_id: &str,
    workspace_id: &str,
    retry_delay: Duration,
) -> Result<(), String> {
    let url = format!(
        "{}/api/v1/workspaces/{}",
        settings.hosted_registry_url,
        utf8_percent_encode(workspace_id, PATH_SEGMENT)
    );
    let mut last = String::new();
    for attempt in 1..=ATTEMPTS {
        if attempt > 1 {
            tokio::time::sleep(retry_delay).await;
        }
        match attempt_delete(client, settings, &url, user_id, workspace_id).await {
            Ok(()) => {
                info!(workspace_id, attempt, "hosted registry data deleted");
                return Ok(());
            }
            Err(failure) => {
                warn!(
                    workspace_id,
                    attempt,
                    upstream = upstream::REGISTRY_DELETE,
                    reason = %failure.reason,
                    "hosted registry delete attempt failed"
                );
                last = failure.reason;
                if !failure.retryable {
                    break;
                }
            }
        }
    }
    Err(last)
}

/// One `DELETE` request. The token travels only in the `Authorization` header, never in logs.
async fn attempt_delete(
    client: &Client,
    settings: &RegistryTokenSettings,
    url: &str,
    user_id: &str,
    workspace_id: &str,
) -> Result<(), Failure> {
    let token = sign(
        settings,
        user_id,
        workspace_id,
        &settings.hosted_registry_url,
    )
    .map_err(|_| Failure {
        reason: "token signing failed".to_string(),
        retryable: false,
    })?;
    let mut headers = reqwest::header::HeaderMap::new();
    let context = tracing::Span::current().context();
    global::get_text_map_propagator(|propagator| {
        propagator.inject_context(&context, &mut HeaderInjector(&mut headers));
    });
    let response = client
        .delete(url)
        .headers(headers)
        .bearer_auth(token)
        .timeout(REQUEST_TIMEOUT)
        .send()
        .await
        .map_err(|err| Failure {
            reason: format!(
                "request failed: {}",
                OutboundError::new(upstream::REGISTRY_DELETE, err)
            ),
            retryable: true,
        })?;
    let status = response.status();
    if status == StatusCode::NO_CONTENT || status == StatusCode::NOT_FOUND {
        Ok(())
    } else {
        Err(Failure {
            reason: format!("unexpected status {status}"),
            retryable: status.is_server_error()
                || status == StatusCode::TOO_MANY_REQUESTS
                || status == StatusCode::REQUEST_TIMEOUT,
        })
    }
}
