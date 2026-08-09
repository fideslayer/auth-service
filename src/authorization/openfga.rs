use reqwest::Client;
use serde::Deserialize;
use serde_json::{json, Value};

use crate::{authorization::AuthorizationRequest, error::ServiceError};

pub(crate) fn canonical_resource(resource_type: &str, resource_id: &str) -> String {
    format!(
        "resource:{}-{}",
        hex_encode(resource_type.as_bytes()),
        hex_encode(resource_id.as_bytes())
    )
}

pub(crate) fn check_request(
    authorization_model_id: &str,
    user_id: &str,
    resource_type: &str,
    resource_id: &str,
    action: &str,
) -> Option<Value> {
    let relation = relation_for_action(action)?;
    Some(json!({
        "authorization_model_id": authorization_model_id,
        "consistency": "HIGHER_CONSISTENCY",
        "tuple_key": {
            "user": canonical_user(user_id),
            "relation": relation,
            "object": canonical_resource(resource_type, resource_id),
        }
    }))
}

pub(crate) async fn check_allowed(
    client: &Client,
    api_url: &str,
    store_id: &str,
    authorization_model_id: &str,
    user_id: &str,
    request: &AuthorizationRequest,
) -> Result<bool, ServiceError> {
    let payload = check_request(
        authorization_model_id,
        user_id,
        &request.resource.resource_type,
        &request.resource.resource_id,
        &request.action,
    )
    .ok_or_else(|| ServiceError::Configuration("unsupported authorization action".to_string()))?;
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

#[derive(Deserialize)]
struct OpenFgaCheckResponse {
    allowed: bool,
}

pub(crate) async fn write_owner(
    client: &Client,
    api_url: &str,
    store_id: &str,
    authorization_model_id: &str,
    user_id: &str,
    resource_type: &str,
    resource_id: &str,
) -> Result<(), ServiceError> {
    let payload = json!({
        "authorization_model_id": authorization_model_id,
        "writes": {"on_duplicate": "ignore", "tuple_keys": [{
            "user": canonical_user(user_id),
            "relation": "owner",
            "object": canonical_resource(resource_type, resource_id)
        }]}
    });
    client
        .post(format!(
            "{}/stores/{store_id}/write",
            api_url.trim_end_matches('/')
        ))
        .json(&payload)
        .send()
        .await?
        .error_for_status()?;
    Ok(())
}

fn canonical_user(user_id: &str) -> String {
    format!("user:{}", hex_encode(user_id.as_bytes()))
}

pub(crate) fn relation_for_action(action: &str) -> Option<&'static str> {
    match action {
        "view" | "read" => Some("viewer"),
        "edit" | "update" | "run" => Some("editor"),
        "manage_access" | "delete" => Some("owner"),
        _ => None,
    }
}

fn hex_encode(value: &[u8]) -> String {
    const DIGITS: &[u8; 16] = b"0123456789abcdef";
    let mut output = String::with_capacity(value.len() * 2);
    for byte in value {
        output.push(DIGITS[(byte >> 4) as usize] as char);
        output.push(DIGITS[(byte & 0x0f) as usize] as char);
    }
    output
}
