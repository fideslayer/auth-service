mod codec;
mod http;
mod lists;
mod requests;
mod workspace;

use reqwest::Client;
#[cfg(test)]
use serde_json::Value;

use crate::{authorization::AuthorizationRequest, error::ServiceError};

pub(crate) use codec::canonical_resource;
pub(crate) use lists::{list_workspace_objects, list_workspace_relationships};
pub(crate) use requests::relation_for_action;

#[cfg(test)]
pub(crate) fn existing_tuple_write_error(body: &str) -> bool {
    http::existing_tuple_write_error(body)
}
pub(crate) use workspace::{
    check_workspace_relation, delete_workspace_relation, replace_workspace_relation,
    write_workspace_relation, write_workspace_relationships,
};

#[cfg(test)]
pub(crate) fn check_request(
    authorization_model_id: &str,
    user_id: &str,
    resource_type: &str,
    resource_id: &str,
    action: &str,
) -> Option<Value> {
    requests::check_request(
        authorization_model_id,
        user_id,
        resource_type,
        resource_id,
        action,
    )
}

#[cfg(test)]
pub(crate) fn workspace_write_request(
    model_id: &str,
    writes: &[(&str, &str, &str)],
    deletes: &[(&str, &str, &str)],
) -> Value {
    workspace::write_request(model_id, writes, deletes)
}

pub(crate) async fn check_allowed(
    client: &Client,
    api_url: &str,
    store_id: &str,
    authorization_model_id: &str,
    user_id: &str,
    request: &AuthorizationRequest,
) -> Result<bool, ServiceError> {
    requests::check_allowed(
        client,
        api_url,
        store_id,
        authorization_model_id,
        user_id,
        request,
    )
    .await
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
    requests::write_owner(
        client,
        api_url,
        store_id,
        authorization_model_id,
        user_id,
        resource_type,
        resource_id,
    )
    .await
}
