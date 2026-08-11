use reqwest::Client;
use serde_json::{json, Value};

use crate::{authorization::AuthorizationRequest, error::ServiceError};

use super::{codec::canonical_user, http};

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
            "object": super::codec::canonical_resource(resource_type, resource_id),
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
    http::check(client, api_url, store_id, payload).await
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
    http::write(
        client,
        api_url,
        store_id,
        json!({"authorization_model_id": authorization_model_id, "writes": {"on_duplicate": "ignore", "tuple_keys": [{"user": canonical_user(user_id), "relation": "owner", "object": super::codec::canonical_resource(resource_type, resource_id)}]}}),
    )
    .await
}

pub(crate) fn relation_for_action(action: &str) -> Option<&'static str> {
    match action {
        "view" | "read" => Some("viewer"),
        "edit" | "update" | "run" => Some("editor"),
        "manage_access" | "delete" => Some("owner"),
        _ => None,
    }
}
