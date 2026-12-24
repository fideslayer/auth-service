mod access_reset;
mod agent;
mod owner_routes;
mod validation;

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

#[tokio::test]
async fn a_person_row_makes_the_member_custom() {
    let app = app();
    assert!(allowed(&app, "auth0|other", "run").await);
    let created = call(
        &app,
        Method::POST,
        GRANTS,
        "auth0|owner",
        Some(grant("person", "auth0|other", "view")),
    )
    .await;
    assert_eq!(created.0, StatusCode::CREATED);
    assert!(allowed(&app, "auth0|other", "view").await);
    assert!(!allowed(&app, "auth0|other", "run").await);
    let missing = call(
        &app,
        Method::POST,
        GRANTS,
        "auth0|owner",
        Some(grant("person", "auth0|ghost", "view")),
    )
    .await;
    assert_eq!(missing.0, StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn invalid_rows_are_bad_requests() {
    let app = app();
    let mut bad = vec![];
    for (field, value) in [
        ("principal_kind", json!("robot")),
        ("action", json!("widen")),
        ("resource_type", json!("widgets")),
        ("environments", json!([])),
        ("environments", json!(["dev"])),
        ("systems", json!([])),
        ("principal_id", json!(" ")),
    ] {
        let mut row = grant("key", "k", "view");
        row[field] = value;
        bad.push(row);
    }
    let mut approve = grant("key", "k", "approve");
    approve["resource_type"] = json!("flows");
    bad.push(approve);
    for row in bad {
        assert_eq!(
            call(&app, Method::POST, GRANTS, "auth0|owner", Some(row.clone()))
                .await
                .0,
            StatusCode::BAD_REQUEST,
            "{row}"
        );
    }
}
