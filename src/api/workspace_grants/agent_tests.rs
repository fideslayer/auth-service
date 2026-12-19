use super::tests_support::*;
use axum::http::{Method, StatusCode};
use serde_json::json;

#[tokio::test]
async fn an_agent_needs_custom_mode_and_is_capped_by_its_person() {
    let app = app();
    let agent = "/v1/workspaces/one/agents/agent%7Cmaya";
    let early = call(
        &app,
        Method::POST,
        GRANTS,
        "auth0|owner",
        Some(grant("agent", "agent|maya", "view")),
    )
    .await;
    assert_eq!(early.0, StatusCode::CONFLICT);
    let body = json!({"person_user_id": "auth0|maya", "mode": "custom"});
    assert_eq!(
        call(&app, Method::PUT, agent, "auth0|owner", Some(body))
            .await
            .0,
        StatusCode::OK
    );
    assert!(!allowed(&app, "agent|maya", "view").await);
    let row = call(
        &app,
        Method::POST,
        GRANTS,
        "auth0|owner",
        Some(grant("agent", "agent|maya", "view")),
    )
    .await;
    assert_eq!(row.0, StatusCode::CREATED);
    assert!(allowed(&app, "agent|maya", "view").await);
    assert!(!allowed(&app, "agent|maya", "run").await);
    let (_, listed) = call(&app, Method::GET, GRANTS, "auth0|owner", None).await;
    assert_eq!(listed["agents"][0]["mode"], json!("custom"));
    assert_eq!(
        call(&app, Method::DELETE, agent, "auth0|owner", None)
            .await
            .0,
        StatusCode::NO_CONTENT
    );
    assert!(!allowed(&app, "agent|maya", "view").await);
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
async fn invalid_rows_and_modes_are_bad_requests() {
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
    let mode = json!({"person_user_id": "auth0|maya", "mode": "all"});
    assert_eq!(
        call(
            &app,
            Method::PUT,
            "/v1/workspaces/one/agents/a",
            "auth0|owner",
            Some(mode)
        )
        .await
        .0,
        StatusCode::BAD_REQUEST
    );
    let member_agent = json!({"person_user_id": "auth0|maya", "mode": "custom"});
    assert_eq!(
        call(
            &app,
            Method::PUT,
            "/v1/workspaces/one/agents/auth0%7Cother",
            "auth0|owner",
            Some(member_agent)
        )
        .await
        .0,
        StatusCode::CONFLICT
    );
}
