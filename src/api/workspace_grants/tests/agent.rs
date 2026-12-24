use crate::api::workspace_grants::tests_support::*;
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
async fn bad_modes_and_a_member_as_agent_are_refused() {
    let app = app();
    let put = |id: &str, mode: &str| {
        (
            format!("/v1/workspaces/one/agents/{id}"),
            json!({"person_user_id": "auth0|maya", "mode": mode}),
        )
    };
    let (uri, body) = put("a", "all");
    assert_eq!(
        call(&app, Method::PUT, &uri, "auth0|owner", Some(body))
            .await
            .0,
        StatusCode::BAD_REQUEST
    );
    let (uri, body) = put("auth0%7Cother", "custom");
    assert_eq!(
        call(&app, Method::PUT, &uri, "auth0|owner", Some(body))
            .await
            .0,
        StatusCode::CONFLICT
    );
    let (uri, body) = put("a", "custom");
    assert_eq!(
        call(&app, Method::PUT, &uri, "auth0|maya", Some(body))
            .await
            .0,
        StatusCode::FORBIDDEN
    );
    assert_eq!(
        call(
            &app,
            Method::DELETE,
            "/v1/workspaces/one/agents/a",
            "auth0|owner",
            None
        )
        .await
        .0,
        StatusCode::NOT_FOUND
    );
}
