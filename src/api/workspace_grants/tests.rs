use super::tests_support::*;
use axum::http::{Method, StatusCode};
use serde_json::json;

#[tokio::test]
async fn only_an_owner_may_write_or_read_rows() {
    let app = app();
    for subject in ["auth0|maya", "auth0|stranger"] {
        let (status, _) = call(&app, Method::GET, GRANTS, subject, None).await;
        assert_eq!(status, StatusCode::FORBIDDEN);
        let (status, _) = call(
            &app,
            Method::POST,
            GRANTS,
            subject,
            Some(grant("key", "k", "view")),
        )
        .await;
        assert_eq!(status, StatusCode::FORBIDDEN);
        let (status, _) = call(
            &app,
            Method::PUT,
            "/v1/workspaces/one/agents/a",
            subject,
            Some(json!({"person_user_id": "auth0|maya", "mode": "custom"})),
        )
        .await;
        assert_eq!(status, StatusCode::FORBIDDEN);
    }
    let (status, _) = call(
        &app,
        Method::GET,
        "/v1/workspaces/nope/grants",
        "auth0|owner",
        None,
    )
    .await;
    assert_eq!(status, StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn a_key_row_is_created_enforced_listed_and_revoked() {
    let app = app();
    assert!(!allowed(&app, "key|ci", "view").await);
    let (status, created) = call(
        &app,
        Method::POST,
        GRANTS,
        "auth0|owner",
        Some(grant("key", "key|ci", "view")),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED);
    assert!(allowed(&app, "key|ci", "view").await);
    assert!(!allowed(&app, "key|ci", "run").await);
    let (_, listed) = call(&app, Method::GET, GRANTS, "auth0|owner", None).await;
    assert_eq!(listed["grants"][0]["principal_id"], json!("key|ci"));
    let again = call(
        &app,
        Method::POST,
        GRANTS,
        "auth0|owner",
        Some(grant("key", "key|ci", "view")),
    )
    .await;
    assert_eq!(again.0, StatusCode::CONFLICT);
    let uri = format!("{GRANTS}/{}", created["id"].as_str().unwrap());
    assert_eq!(
        call(&app, Method::DELETE, &uri, "auth0|owner", None)
            .await
            .0,
        StatusCode::NO_CONTENT
    );
    assert!(!allowed(&app, "key|ci", "view").await);
    assert_eq!(
        call(&app, Method::DELETE, &uri, "auth0|owner", None)
            .await
            .0,
        StatusCode::NOT_FOUND
    );
}
