use reqwest::Client;
use serde::Deserialize;
use serde_json::Value;

use crate::error::ServiceError;

pub(super) async fn check(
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

pub(super) async fn write(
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

pub(super) fn existing_tuple_write_error(body: &str) -> bool {
    body.contains("write_failed_due_to_invalid_input")
        && body.contains("cannot write a tuple which already exists")
}

#[derive(Deserialize)]
pub(super) struct OpenFgaCheckResponse {
    pub(super) allowed: bool,
}

#[derive(Deserialize)]
pub(super) struct OpenFgaListObjectsResponse {
    pub(super) objects: Vec<String>,
}

#[derive(Deserialize)]
pub(super) struct OpenFgaReadResponse {
    pub(super) tuples: Vec<OpenFgaTuple>,
}

#[derive(Deserialize)]
pub(super) struct OpenFgaTuple {
    pub(super) key: OpenFgaTupleKey,
}

#[derive(Deserialize)]
pub(super) struct OpenFgaTupleKey {
    pub(super) user: String,
    pub(super) relation: String,
    #[allow(dead_code)]
    pub(super) object: String,
}
