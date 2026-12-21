use base64::{engine::general_purpose::STANDARD, Engine};
use std::{
    future::Future,
    sync::{Arc, Mutex, MutexGuard, PoisonError},
};

use axum::{
    body::Body,
    http::{Request, StatusCode},
};
use jsonwebtoken::{decode, Algorithm, DecodingKey, Validation};
use ring::{rand::SystemRandom, signature::Ed25519KeyPair};
use serde_json::{json, Value};
use tower::ServiceExt;

use crate::{
    api::{
        support_tests::{response_body, settings, valid_claims, SERVICE_KEY},
        tokens_tests::token,
    },
    config::Settings,
    user_capabilities::InMemoryUserCapabilityRepository,
    workspaces::{InMemoryWorkspaceRepository, Workspace, WorkspaceMembership, WorkspaceRole},
};

pub(super) const HOSTED: &str = "https://registry.hosted.example";
// Process-wide env is shared by the tests in this binary, so each test holds this lock.
pub(crate) static ENV_LOCK: Mutex<()> = Mutex::new(());

/// Holds the env lock and clears the registry signing key, so the registry call is skipped.
/// Keep the guard for the whole test.
pub(crate) fn no_registry_env() -> MutexGuard<'static, ()> {
    let guard = ENV_LOCK.lock().unwrap_or_else(PoisonError::into_inner);
    std::env::remove_var("REGISTRY_TOKEN_SIGNING_KEY");
    guard
}

pub(crate) fn block_on<F: Future>(future: F) -> F::Output {
    tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .expect("runtime")
        .block_on(future)
}

pub(crate) fn signing_key_pem() -> String {
    let der = Ed25519KeyPair::generate_pkcs8(&SystemRandom::new()).expect("ed25519 key");
    let body = STANDARD.encode(der.as_ref());
    format!(
        "-----BEGIN PRIVATE KEY-----
{body}
-----END PRIVATE KEY-----
"
    )
}

pub(super) fn set_env(pem: Option<&str>) {
    match pem {
        Some(pem) => {
            std::env::set_var("REGISTRY_TOKEN_SIGNING_KEY", pem);
            std::env::set_var("REGISTRY_TOKEN_ISSUER", "https://auth.example/");
            std::env::set_var("HOSTED_REGISTRY_URL", HOSTED);
        }
        None => {
            std::env::remove_var("REGISTRY_TOKEN_SIGNING_KEY");
            std::env::remove_var("REGISTRY_TOKEN_ISSUER");
            std::env::remove_var("HOSTED_REGISTRY_URL");
        }
    }
}

pub(super) fn app(workspace_registry_url: Option<&str>) -> axum::Router {
    let repository = Arc::new(InMemoryWorkspaceRepository::new());
    let now = jiff::Timestamp::now();
    repository.seed_workspace(Workspace {
        id: "one".into(),
        name: "Workspace one".into(),
        created_by: "auth0|owner".into(),
        archived_at: None,
        created_at: now,
        updated_at: now,
        registry_url: workspace_registry_url.map(str::to_owned),
    });
    repository.seed_membership(WorkspaceMembership {
        workspace_id: "one".into(),
        user_id: "auth0|member".into(),
        role: WorkspaceRole::Member,
    });
    let settings: Settings = settings();
    crate::api::router(
        Arc::new(settings),
        reqwest::Client::new(),
        repository,
        Arc::new(InMemoryUserCapabilityRepository::default()),
    )
}

pub(super) fn bearer(subject: &str) -> String {
    let mut claims = valid_claims();
    claims["sub"] = json!(subject);
    format!("Bearer {}", token(claims))
}

pub(super) async fn post_token(app: &axum::Router, subject: &str) -> axum::response::Response {
    app.clone()
        .oneshot(
            Request::post("/v1/workspaces/one/registry-token")
                .header("x-auth-service-key", SERVICE_KEY)
                .header("authorization", bearer(subject))
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap()
}

pub(super) async fn jwks(app: &axum::Router) -> Value {
    let response = app
        .clone()
        .oneshot(
            Request::get("/v1/registry-token/jwks.json")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(response.status(), StatusCode::OK);
    response_body(response).await
}

pub(super) fn verify(access_token: &str, jwks: &Value, audience: &str) -> Value {
    let key = &jwks["keys"][0];
    let decoding = DecodingKey::from_ed_components(key["x"].as_str().unwrap()).unwrap();
    let mut validation = Validation::new(Algorithm::EdDSA);
    validation.set_audience(&[audience]);
    validation.set_issuer(&["https://auth.example/"]);
    decode::<Value>(access_token, &decoding, &validation)
        .expect("token verifies against the JWKS key")
        .claims
}
