use reqwest::Client;
use serde_json::Value;

use crate::error::ServiceError;

pub(crate) async fn write(
    client: &Client,
    api_url: &str,
    store_id: &str,
    payload: Value,
) -> Result<(), ServiceError> {
    let response = client
        .post(format!(
            "{}/stores/{store_id}/write",
            api_url.trim_end_matches('/')
        ))
        .json(&payload)
        .send()
        .await?;
    if response.status().is_success() {
        return Ok(());
    }
    let status = response.status();
    let body = response.text().await?;
    if existing_tuple_write_error(&body) {
        return Ok(());
    }
    Err(ServiceError::OpenFgaWrite(format!("{status}: {body}")))
}

pub(crate) fn existing_tuple_write_error(body: &str) -> bool {
    body.contains("write_failed_due_to_invalid_input")
        && body.contains("cannot write a tuple which already exists")
}
