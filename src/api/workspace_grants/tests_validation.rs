use super::tests_support::*;
use axum::http::{Method, StatusCode};
use serde_json::json;

#[tokio::test]
async fn a_principal_id_is_limited_to_256_characters_not_bytes() {
    let app = app();
    let fits = "é".repeat(256);
    let (status, _) = call(
        &app,
        Method::POST,
        GRANTS,
        "auth0|owner",
        Some(grant("key", &fits, "view")),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED);
    let too_long = "é".repeat(257);
    let (status, _) = call(
        &app,
        Method::POST,
        GRANTS,
        "auth0|owner",
        Some(grant("key", &too_long, "view")),
    )
    .await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
}

#[tokio::test]
async fn system_ids_are_trimmed_and_environments_do_not_repeat() {
    let app = app();
    let mut row = grant("key", "key|sys", "view");
    row["systems"] = json!([" sys-1 "]);
    let (status, _) = call(&app, Method::POST, GRANTS, "auth0|owner", Some(row)).await;
    assert_eq!(status, StatusCode::CREATED);
    let (_, listed) = call(&app, Method::GET, GRANTS, "auth0|owner", None).await;
    assert_eq!(listed["grants"][0]["systems"], json!(["sys-1"]));
    let mut repeated = grant("key", "key|env", "view");
    repeated["environments"] = json!(["staging", "staging"]);
    let (status, _) = call(&app, Method::POST, GRANTS, "auth0|owner", Some(repeated)).await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
}
