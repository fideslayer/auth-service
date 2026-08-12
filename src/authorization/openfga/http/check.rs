use reqwest::Client;
use serde_json::Value;

use crate::error::ServiceError;

use super::responses::OpenFgaCheckResponse;

pub(crate) async fn check(
    client: &Client,
    api_url: &str,
    store_id: &str,
    payload: Value,
) -> Result<bool, ServiceError> {
    let response = client
        .post(format!(
            "{}/stores/{store_id}/check",
            api_url.trim_end_matches('/')
        ))
        .json(&payload)
        .send()
        .await?
        .error_for_status()?;
    Ok(response.json::<OpenFgaCheckResponse>().await?.allowed)
}
