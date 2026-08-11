use crate::{authorization::AuthorizationRequest, error::ServiceError};
use reqwest::Client;
use serde::Deserialize;
use serde_json::{json, Value};

pub(crate) fn canonical_resource(resource_type: &str, resource_id: &str) -> String {
    format!(
        "resource:{}-{}",
        hex_encode(resource_type.as_bytes()),
        hex_encode(resource_id.as_bytes())
    )
}

pub(crate) fn canonical_workspace(workspace_id: &str) -> String {
    format!("workspace:{}", hex_encode(workspace_id.as_bytes()))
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
    check(client, api_url, store_id, payload).await
}

pub(crate) async fn check_workspace_relation(
    client: &Client,
    api_url: &str,
    store_id: &str,
    model_id: &str,
    user_id: &str,
    relation: &str,
    workspace_id: &str,
) -> Result<bool, ServiceError> {
    check(
        client,
        api_url,
        store_id,
        json!({"authorization_model_id": model_id, "consistency": "HIGHER_CONSISTENCY", "tuple_key": {"user": canonical_user(user_id), "relation": relation, "object": canonical_workspace(workspace_id)}}),
    )
    .await
}

async fn check(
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

pub(crate) async fn write_owner(
    client: &Client,
    api_url: &str,
    store_id: &str,
    authorization_model_id: &str,
    user_id: &str,
    resource_type: &str,
    resource_id: &str,
) -> Result<(), ServiceError> {
    write(
        client,
        api_url,
        store_id,
        json!({"authorization_model_id": authorization_model_id, "writes": {"on_duplicate": "ignore", "tuple_keys": [{"user": canonical_user(user_id), "relation": "owner", "object": canonical_resource(resource_type, resource_id)}]}}),
    )
    .await
}

pub(crate) async fn write_workspace_relation(
    client: &Client,
    api_url: &str,
    store_id: &str,
    model_id: &str,
    user_id: &str,
    relation: &str,
    workspace_id: &str,
) -> Result<(), ServiceError> {
    write_workspace_relations(
        client,
        api_url,
        store_id,
        model_id,
        &[(user_id, relation, workspace_id)],
        &[],
    )
    .await
}

#[allow(clippy::too_many_arguments)]
pub(crate) async fn replace_workspace_relation(
    client: &Client,
    api_url: &str,
    store_id: &str,
    model_id: &str,
    user_id: &str,
    from_relation: &str,
    to_relation: &str,
    workspace_id: &str,
) -> Result<(), ServiceError> {
    write_workspace_relations(
        client,
        api_url,
        store_id,
        model_id,
        &[(user_id, to_relation, workspace_id)],
        &[(user_id, from_relation, workspace_id)],
    )
    .await
}

pub(crate) async fn delete_workspace_relation(
    client: &Client,
    api_url: &str,
    store_id: &str,
    model_id: &str,
    user_id: &str,
    relation: &str,
    workspace_id: &str,
) -> Result<(), ServiceError> {
    write_workspace_relations(
        client,
        api_url,
        store_id,
        model_id,
        &[],
        &[(user_id, relation, workspace_id)],
    )
    .await
}

async fn write_workspace_relations(
    client: &Client,
    api_url: &str,
    store_id: &str,
    model_id: &str,
    writes: &[(&str, &str, &str)],
    deletes: &[(&str, &str, &str)],
) -> Result<(), ServiceError> {
    let tuple = |(user, relation, workspace): &(&str, &str, &str)| json!({"user": canonical_user(user), "relation": relation, "object": canonical_workspace(workspace)});
    write(client, api_url, store_id, json!({
        "authorization_model_id": model_id,
        "writes": {"on_duplicate": "ignore", "tuple_keys": writes.iter().map(tuple).collect::<Vec<_>>()},
        "deletes": {"tuple_keys": deletes.iter().map(tuple).collect::<Vec<_>>()}
    })).await
}

async fn write(
    client: &Client,
    api_url: &str,
    store_id: &str,
    payload: Value,
) -> Result<(), ServiceError> {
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

pub(crate) async fn list_workspace_objects(
    client: &Client,
    api_url: &str,
    store_id: &str,
    model_id: &str,
    user_id: &str,
) -> Result<Vec<String>, ServiceError> {
    let response = client.post(format!("{}/stores/{store_id}/list-objects", api_url.trim_end_matches('/')))
        .json(&json!({"authorization_model_id": model_id, "type": "workspace", "relation": "member", "user": canonical_user(user_id), "consistency": "HIGHER_CONSISTENCY"}))
        .send().await?.error_for_status()?;
    let objects = response.json::<OpenFgaListObjectsResponse>().await?.objects;
    objects
        .into_iter()
        .map(|object| workspace_id_from_object(&object))
        .collect::<Result<Vec<_>, _>>()
        .map(|ids| ids.into_iter().flatten().collect())
}

pub(crate) async fn list_workspace_memberships(
    client: &Client,
    api_url: &str,
    store_id: &str,
    model_id: &str,
    workspace_id: &str,
) -> Result<Vec<(String, String)>, ServiceError> {
    let response = client
        .get(format!(
            "{}/stores/{store_id}/read",
            api_url.trim_end_matches('/')
        ))
        .query(&[
            ("authorization_model_id", model_id),
            (
                "tuple_key.object",
                canonical_workspace(workspace_id).as_str(),
            ),
        ])
        .send()
        .await?
        .error_for_status()?;
    let response = response.json::<OpenFgaReadResponse>().await?;
    response
        .tuples
        .into_iter()
        .filter(|tuple| tuple.key.relation == "owner" || tuple.key.relation == "member")
        .map(|tuple| {
            user_id_from_user(&tuple.key.user)
                .map(|user| user.map(|user| (user, tuple.key.relation)))
        })
        .collect::<Result<Vec<_>, _>>()
        .map(|memberships| memberships.into_iter().flatten().collect())
}

fn workspace_id_from_object(value: &str) -> Result<Option<String>, ServiceError> {
    value.strip_prefix("workspace:").map(hex_decode).transpose()
}
fn user_id_from_user(value: &str) -> Result<Option<String>, ServiceError> {
    value.strip_prefix("user:").map(hex_decode).transpose()
}
fn hex_decode(value: &str) -> Result<String, ServiceError> {
    if !value.len().is_multiple_of(2) {
        return Err(ServiceError::Configuration(
            "invalid OpenFGA canonical identifier".into(),
        ));
    }
    let bytes = (0..value.len())
        .step_by(2)
        .map(|index| {
            u8::from_str_radix(&value[index..index + 2], 16).map_err(|_| {
                ServiceError::Configuration("invalid OpenFGA canonical identifier".into())
            })
        })
        .collect::<Result<Vec<_>, _>>()?;
    String::from_utf8(bytes)
        .map_err(|_| ServiceError::Configuration("invalid OpenFGA canonical identifier".into()))
}

#[derive(Deserialize)]
struct OpenFgaCheckResponse {
    allowed: bool,
}
#[derive(Deserialize)]
struct OpenFgaListObjectsResponse {
    objects: Vec<String>,
}
#[derive(Deserialize)]
struct OpenFgaReadResponse {
    tuples: Vec<OpenFgaTuple>,
}
#[derive(Deserialize)]
struct OpenFgaTuple {
    key: OpenFgaTupleKey,
}
#[derive(Deserialize)]
struct OpenFgaTupleKey {
    user: String,
    relation: String,
    #[allow(dead_code)]
    object: String,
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
