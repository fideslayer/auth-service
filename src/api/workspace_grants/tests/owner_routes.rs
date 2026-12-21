use crate::api::workspace_grants::tests_support::*;
use axum::http::{Method, StatusCode};
use serde_json::json;

#[tokio::test]
async fn a_non_owner_cannot_delete_a_row() {
    let app = app();
    let (_, created) = call(
        &app,
        Method::POST,
        GRANTS,
        "auth0|owner",
        Some(grant("key", "key|ci", "view")),
    )
    .await;
    let uri = format!("{GRANTS}/{}", created["id"].as_str().unwrap());
    assert_eq!(
        call(&app, Method::DELETE, &uri, "auth0|maya", None).await.0,
        StatusCode::FORBIDDEN
    );
    assert!(allowed(&app, "key|ci", "view").await);
}

#[tokio::test]
async fn an_archived_workspace_has_no_grant_routes() {
    let app = archived_app();
    let (status, _) = call(&app, Method::GET, GRANTS, "auth0|owner", None).await;
    assert_eq!(status, StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn a_listed_row_keeps_its_systems() {
    let app = app();
    let mut row = grant("key", "key|ci", "view");
    row["systems"] = json!(["sys-1"]);
    let (status, _) = call(&app, Method::POST, GRANTS, "auth0|owner", Some(row)).await;
    assert_eq!(status, StatusCode::CREATED);
    let (_, listed) = call(&app, Method::GET, GRANTS, "auth0|owner", None).await;
    assert_eq!(listed["grants"][0]["systems"], json!(["sys-1"]));
}
