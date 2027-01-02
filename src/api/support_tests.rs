use std::{sync::Arc, time::Duration};

use axum::{
    body::{to_bytes, Body},
    http::Request,
};
use serde_json::{json, Value};

use super::router;
use crate::{
    config::Settings,
    user_capabilities::InMemoryUserCapabilityRepository,
    workspaces::{InMemoryWorkspaceRepository, Workspace, WorkspaceRole},
};

pub(super) const ISSUER: &str = "https://issuer.example/";
pub(super) const AUDIENCE: &str = "audience";
pub(super) const KID: &str = "integration-test-key";
pub(super) const SERVICE_KEY: &str = "service-test-key";
pub(super) const SECRET: &[u8] = b"integration-test-secret-with-enough-entropy";
pub(super) const JWKS_KEY: &str = "aW50ZWdyYXRpb24tdGVzdC1zZWNyZXQtd2l0aC1lbm91Z2gtZW50cm9weQ";
pub(super) fn settings() -> Settings {
    Settings {
        bind_addr: "127.0.0.1:0".to_string(),
        database_url: "postgres://unused:test@localhost/auth-service".to_string(),
        issuer: ISSUER.to_string(),
        audiences: vec![AUDIENCE.to_string()],
        jwks_url: "https://issuer.example/.well-known/jwks.json".to_string(),
        jwks_json: Some(
            json!({"keys": [{"kty": "oct", "kid": KID, "alg": "HS256", "k": JWKS_KEY}]})
                .to_string(),
        ),
        algorithm: "HS256".to_string(),
        service_api_key: SERVICE_KEY.to_string(),
        management_client_id: Some("client".to_string()),
        management_client_secret: Some("secret".to_string()),
        management_audience: None,
        idp_user_deletion: crate::config::IdpUserDeletion::Auth0,
        web_client_id: None,
        jwks_cache_ttl: Duration::from_secs(300),
        additional_issuers: Vec::new(),
        jwks_request_timeout: Duration::from_secs(5),
        github_oidc: crate::config::GithubOidcSettings::default(),
        invite_email: crate::config::InviteEmailSettings::default(),
        web_cors_allowed_origins: Vec::new(),
    }
}

#[allow(dead_code)]
pub(super) fn request_with_service_key(mut request: Request<Body>) -> Request<Body> {
    request
        .headers_mut()
        .insert("x-auth-service-key", SERVICE_KEY.parse().unwrap());
    request
}

#[allow(dead_code)]
pub(super) async fn response_body(response: axum::response::Response) -> Value {
    let body = to_bytes(response.into_body(), usize::MAX)
        .await
        .expect("response body");
    serde_json::from_slice(&body).expect("JSON response")
}

#[allow(dead_code)]
pub(super) fn authorize_body() -> Body {
    Body::from(
        json!({
            "action": "run",
            "resource": {
                "resource_type": "flow",
                "resource_id": "flow_1",
                "workspace_id": "workspace_1"
            }
        })
        .to_string(),
    )
}

pub(super) fn valid_claims() -> Value {
    json!({
        "email": "integration@example.com",
        "email_verified": true,
        "scope": "fideslayer:read",
        "https://fideslayer.com/workspace_ids": ["workspace_1"],
        "https://fideslayer.com/clearance": "restricted",
        "https://fideslayer.com/account_status": "active",
        "https://fideslayer.com/mfa_verified": true
    })
}

pub(super) fn app() -> axum::Router {
    app_with_seeded_memberships(
        &["workspace_1"],
        &[("workspace_1", "auth0|integration", WorkspaceRole::Owner)],
    )
}

pub(super) fn app_with_seeded_memberships(
    workspace_ids: &[&str],
    memberships: &[(&str, &str, WorkspaceRole)],
) -> axum::Router {
    let repository = Arc::new(InMemoryWorkspaceRepository::new());
    let now = jiff::Timestamp::now();
    for workspace_id in workspace_ids {
        repository.seed_workspace(Workspace {
            id: (*workspace_id).to_string(),
            name: format!("Workspace {}", workspace_id),
            created_by: "auth0|integration".to_string(),
            archived_at: None,
            created_at: now,
            updated_at: now,
            registry_url: None,
        });
    }
    for (workspace_id, user_id, role) in memberships {
        repository.seed_membership(crate::workspaces::WorkspaceMembership {
            workspace_id: (*workspace_id).into(),
            user_id: (*user_id).into(),
            role: *role,
        });
    }
    app_with_repository(repository)
}

pub(super) fn app_with_repository(repository: Arc<InMemoryWorkspaceRepository>) -> axum::Router {
    router(
        Arc::new(settings()),
        reqwest::Client::new(),
        repository,
        Arc::new(InMemoryUserCapabilityRepository::default()),
    )
}

#[allow(dead_code)]
pub(super) fn merge_object(target: &mut Value, overrides: Value) {
    if let (Some(target), Some(overrides)) = (target.as_object_mut(), overrides.as_object()) {
        for (key, value) in overrides {
            if let (Some(target_child), Some(overrides_child)) =
                (target.get_mut(key), value.as_object())
            {
                merge_object(target_child, Value::Object(overrides_child.clone()));
            } else {
                target.insert(key.clone(), value.clone());
            }
        }
    }
}
