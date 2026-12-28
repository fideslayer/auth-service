use crate::api::workspace_grants::tests_support::*;
use axum::http::{Method, StatusCode};
use serde_json::json;

#[tokio::test]
async fn an_owner_resets_a_custom_member_to_full_access() {
    let app = app();
    let created = call(
        &app,
        Method::POST,
        GRANTS,
        "auth0|owner",
        Some(grant("person", "auth0|other", "view")),
    )
    .await;
    assert_eq!(created.0, StatusCode::CREATED);
    assert!(!allowed(&app, "auth0|other", "run").await);
    let reset = format!("{WORKSPACE}/members/auth0%7Cother/reset-access");
    assert_eq!(
        call(&app, Method::POST, &reset, "auth0|owner", None)
            .await
            .0,
        StatusCode::NO_CONTENT
    );
    assert!(allowed(&app, "auth0|other", "run").await);
    let (_, listed) = call(&app, Method::GET, GRANTS, "auth0|owner", None).await;
    assert_eq!(listed["grants"], json!([]));
}

#[tokio::test]
async fn reset_is_owner_only_and_refuses_an_unknown_member() {
    let app = app();
    let reset = format!("{WORKSPACE}/members/auth0%7Cother/reset-access");
    assert_eq!(
        call(&app, Method::POST, &reset, "auth0|maya", None).await.0,
        StatusCode::FORBIDDEN
    );
    let ghost = format!("{WORKSPACE}/members/auth0%7Cghost/reset-access");
    assert_eq!(
        call(&app, Method::POST, &ghost, "auth0|owner", None)
            .await
            .0,
        StatusCode::NOT_FOUND
    );
}

#[tokio::test]
async fn reset_keeps_agent_and_key_rows() {
    let app = app();
    let agent = "/v1/workspaces/one/agents/agent%7Cother";
    let mode = json!({"person_user_id": "auth0|other", "mode": "custom"});
    assert_eq!(
        call(&app, Method::PUT, agent, "auth0|owner", Some(mode))
            .await
            .0,
        StatusCode::OK
    );
    for row in [
        grant("person", "auth0|other", "view"),
        grant("agent", "agent|other", "view"),
        grant("key", "key|other", "view"),
    ] {
        let (status, _) = call(&app, Method::POST, GRANTS, "auth0|owner", Some(row)).await;
        assert_eq!(status, StatusCode::CREATED);
    }
    let reset = format!("{WORKSPACE}/members/auth0%7Cother/reset-access");
    assert_eq!(
        call(&app, Method::POST, &reset, "auth0|owner", None)
            .await
            .0,
        StatusCode::NO_CONTENT
    );
    let (_, listed) = call(&app, Method::GET, GRANTS, "auth0|owner", None).await;
    let rows: Vec<(&str, &str)> = listed["grants"]
        .as_array()
        .unwrap()
        .iter()
        .map(|row| {
            (
                row["principal_kind"].as_str().unwrap(),
                row["principal_id"].as_str().unwrap(),
            )
        })
        .collect();
    assert!(rows.contains(&("agent", "agent|other")));
    assert!(rows.contains(&("key", "key|other")));
    assert!(!rows.contains(&("person", "auth0|other")));
    assert_eq!(listed["agents"][0]["mode"], json!("custom"));
}

#[tokio::test]
async fn reset_of_a_default_full_member_returns_204_each_time() {
    let app = app();
    let reset = format!("{WORKSPACE}/members/auth0%7Cmaya/reset-access");
    for _ in 0..2 {
        assert_eq!(
            call(&app, Method::POST, &reset, "auth0|owner", None)
                .await
                .0,
            StatusCode::NO_CONTENT
        );
    }
    assert!(allowed(&app, "auth0|maya", "run").await);
}

const WORKSPACE: &str = "/v1/workspaces/one";
