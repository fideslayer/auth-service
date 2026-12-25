use std::sync::Arc;

use axum::{body::Body, http::Request, http::StatusCode, Router};
use serde_json::json;
use tower::ServiceExt;

use super::fake_resend::start_fake_resend;
use super::support_tests::{post_membership, repository_with_owned_workspace, OWNER};
use crate::api::support_tests::{response_body, settings};
use crate::config::InviteEmailSettings;
use crate::user_capabilities::InMemoryUserCapabilityRepository;

fn app_with_resend(base_url: &str, api_key: Option<&str>) -> Router {
    let mut settings = settings();
    settings.invite_email = InviteEmailSettings {
        resend_api_key: api_key.map(str::to_owned),
        resend_api_url: base_url.to_owned(),
        ..InviteEmailSettings::default()
    };
    crate::api::router(
        Arc::new(settings),
        reqwest::Client::new(),
        repository_with_owned_workspace(),
        Arc::new(InMemoryUserCapabilityRepository::default()),
    )
}

fn invite_request(email: &str) -> Request<Body> {
    post_membership(OWNER, json!({"email": email, "role": "member"}))
}

#[tokio::test]
async fn new_invite_sends_one_email_to_the_invitee() {
    let (base_url, fake) = start_fake_resend(StatusCode::OK).await;
    let app = app_with_resend(&base_url, Some("re_test_key"));

    let response = app
        .oneshot(invite_request("Invitee@Example.com"))
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::OK);
    assert_eq!(response_body(response).await["email_delivery"], "sent");
    let requests = fake.requests.lock().unwrap().clone();
    assert_eq!(requests.len(), 1);
    let (auth, body) = &requests[0];
    assert_eq!(auth.as_deref(), Some("Bearer re_test_key"));
    assert_eq!(body["to"], json!(["invitee@example.com"]));
    assert_eq!(body["from"], "FidesLayer <invites@fideslayer.com>");
    assert_eq!(
        body["subject"],
        "caller@example.com invited you to Workspace 1 on FidesLayer"
    );
    assert!(body["text"]
        .as_str()
        .unwrap()
        .contains("with this exact email address"));
}

#[tokio::test]
async fn re_invite_of_the_same_email_sends_nothing() {
    let (base_url, fake) = start_fake_resend(StatusCode::OK).await;
    let app = app_with_resend(&base_url, Some("re_test_key"));
    app.clone()
        .oneshot(invite_request("invitee@example.com"))
        .await
        .unwrap();

    let response = app
        .oneshot(invite_request("invitee@example.com"))
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::OK);
    assert_eq!(response_body(response).await["email_delivery"], "skipped");
    assert_eq!(fake.requests.lock().unwrap().len(), 1);
}

#[tokio::test]
async fn missing_api_key_skips_the_email() {
    let (base_url, fake) = start_fake_resend(StatusCode::OK).await;
    let app = app_with_resend(&base_url, None);

    let response = app
        .oneshot(invite_request("invitee@example.com"))
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::OK);
    assert_eq!(response_body(response).await["email_delivery"], "skipped");
    assert!(fake.requests.lock().unwrap().is_empty());
}

#[tokio::test]
async fn resend_error_keeps_the_invite_and_reports_failed() {
    let (base_url, fake) = start_fake_resend(StatusCode::INTERNAL_SERVER_ERROR).await;
    let app = app_with_resend(&base_url, Some("re_test_key"));

    let response = app
        .oneshot(invite_request("invitee@example.com"))
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::OK);
    assert_eq!(response_body(response).await["email_delivery"], "failed");
    assert_eq!(fake.requests.lock().unwrap().len(), 1);
}

#[tokio::test]
async fn the_invitation_email_request_carries_traceparent_and_no_tracestate() {
    let (base_url, fake) = start_fake_resend(StatusCode::OK).await;
    let app = app_with_resend(&base_url, Some("re_test_key"));

    let _ = crate::outbound_trace::test_support::in_upstream_trace(
        app.oneshot(invite_request("Invitee@Example.com")),
    )
    .await
    .unwrap();

    let trace = fake.trace.lock().unwrap();
    assert_eq!(trace.len(), 1);
    let (traceparent, tracestate) = &trace[0];
    assert!(
        traceparent
            .as_deref()
            .is_some_and(|value| value.starts_with("00-4bf92f3577b34da6a3ce929d0e0e4736-")),
        "traceparent: {traceparent:?}"
    );
    assert_eq!(tracestate, &None);
}
