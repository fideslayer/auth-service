use reqwest::Client;
use serde_json::json;

use crate::error::ServiceError;

use super::{
    codec::{canonical_user, canonical_workspace, user_id_from_user, workspace_id_from_object},
    http::{OpenFgaListObjectsResponse, OpenFgaReadResponse},
};

pub(crate) async fn list_workspace_objects(
    client: &Client,
    api_url: &str,
    store_id: &str,
    model_id: &str,
    user_id: &str,
) -> Result<Vec<String>, ServiceError> {
    let response = client
        .post(format!(
            "{}/stores/{store_id}/list-objects",
            api_url.trim_end_matches('/')
        ))
        .json(&json!({"authorization_model_id": model_id, "type": "workspace", "relation": "member", "user": canonical_user(user_id), "consistency": "HIGHER_CONSISTENCY"}))
        .send()
        .await?
        .error_for_status()?;
    response
        .json::<OpenFgaListObjectsResponse>()
        .await?
        .objects
        .into_iter()
        .map(|object| workspace_id_from_object(&object))
        .collect::<Result<Vec<_>, _>>()
        .map(|ids| ids.into_iter().flatten().collect())
}

pub(crate) async fn list_workspace_relationships(
    client: &Client,
    api_url: &str,
    store_id: &str,
    model_id: &str,
    workspace_id: &str,
    relations: &[&str],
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
        .error_for_status()?
        .json::<OpenFgaReadResponse>()
        .await?;
    response
        .tuples
        .into_iter()
        .filter(|tuple| relations.contains(&tuple.key.relation.as_str()))
        .map(|tuple| {
            user_id_from_user(&tuple.key.user)
                .map(|user_id| user_id.map(|user_id| (user_id, tuple.key.relation)))
        })
        .collect::<Result<Vec<_>, _>>()
        .map(|memberships| memberships.into_iter().flatten().collect())
}
