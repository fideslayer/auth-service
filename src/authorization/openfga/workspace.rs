use reqwest::Client;
use serde_json::{json, Value};

use crate::error::ServiceError;

use super::{
    codec::{canonical_user, canonical_workspace},
    http,
};

pub(crate) async fn check_workspace_relation(
    client: &Client,
    api_url: &str,
    store_id: &str,
    model_id: &str,
    user_id: &str,
    relation: &str,
    workspace_id: &str,
) -> Result<bool, ServiceError> {
    http::check(
        client,
        api_url,
        store_id,
        json!({"authorization_model_id": model_id, "consistency": "HIGHER_CONSISTENCY", "tuple_key": {"user": canonical_user(user_id), "relation": relation, "object": canonical_workspace(workspace_id)}}),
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

pub(crate) async fn replace_workspace_relation(
    client: &Client,
    api_url: &str,
    store_id: &str,
    model_id: &str,
    user_id: &str,
    roles: (&str, &str),
    workspace_id: &str,
) -> Result<(), ServiceError> {
    write_workspace_relations(
        client,
        api_url,
        store_id,
        model_id,
        &[(user_id, roles.1, workspace_id)],
        &[(user_id, roles.0, workspace_id)],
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

pub(crate) async fn write_workspace_relationships(
    client: &Client,
    api_url: &str,
    store_id: &str,
    model_id: &str,
    writes: &[(&str, &str, &str)],
    deletes: &[(&str, &str, &str)],
) -> Result<(), ServiceError> {
    write_workspace_relations(client, api_url, store_id, model_id, writes, deletes).await
}

async fn write_workspace_relations(
    client: &Client,
    api_url: &str,
    store_id: &str,
    model_id: &str,
    writes: &[(&str, &str, &str)],
    deletes: &[(&str, &str, &str)],
) -> Result<(), ServiceError> {
    http::write(
        client,
        api_url,
        store_id,
        write_request(model_id, writes, deletes),
    )
    .await
}

pub(super) fn write_request(
    model_id: &str,
    writes: &[(&str, &str, &str)],
    deletes: &[(&str, &str, &str)],
) -> Value {
    let tuple = |(user_id, relation, workspace_id): &(&str, &str, &str)| json!({"user": canonical_user(user_id), "relation": relation, "object": canonical_workspace(workspace_id)});
    let mut request = json!({
        "authorization_model_id": model_id,
        "writes": {"on_duplicate": "ignore", "tuple_keys": writes.iter().map(tuple).collect::<Vec<_>>()}
    });
    if !deletes.is_empty() {
        request["deletes"] = json!({"tuple_keys": deletes.iter().map(tuple).collect::<Vec<_>>()});
    }
    request
}
