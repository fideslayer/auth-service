use std::{net::SocketAddr, sync::Arc};

use axum::{
    extract::State,
    http::HeaderMap,
    routing::{get, post},
    Json, Router,
};
use serde::Serialize;
use utoipa::{
    openapi::security::{ApiKey, ApiKeyValue, Http, HttpAuthScheme, SecurityScheme},
    OpenApi,
};
use utoipa_swagger_ui::SwaggerUi;

use crate::{auth, authorization, config::Settings, error::ServiceError};

#[derive(Clone)]
pub(crate) struct AppState {
    settings: Arc<Settings>,
    client: reqwest::Client,
    cache: auth::JwksCache,
}

#[derive(Debug, Serialize, utoipa::ToSchema)]
struct HealthResponse {
    ok: bool,
    service: &'static str,
}

#[derive(OpenApi)]
#[openapi(
    paths(health, verify, authorize),
    components(schemas(
        HealthResponse,
        auth::AuthenticatedPrincipal,
        authorization::AuthorizationRequest,
        authorization::ResourceAttributes,
        authorization::RequestContext,
        authorization::AuthorizationDecision,
    )),
    tags((name = "auth", description = "FidesLayer identity verification API"))
)]
struct ApiDoc;

impl ApiDoc {
    fn document() -> utoipa::openapi::OpenApi {
        let mut document = Self::openapi();
        let components = document.components.get_or_insert_with(Default::default);
        components.add_security_scheme(
            "service_key",
            SecurityScheme::ApiKey(ApiKey::Header(ApiKeyValue::with_description(
                "X-Auth-Service-Key",
                "Internal service-to-service authentication key.",
            ))),
        );
        components.add_security_scheme(
            "bearer_auth",
            SecurityScheme::Http(Http::new(HttpAuthScheme::Bearer)),
        );
        document
    }
}

pub(crate) fn router(settings: Arc<Settings>, client: reqwest::Client) -> Router {
    Router::new()
        .route("/health", get(health))
        .route("/v1/verify", post(verify))
        .route("/v1/authorize", post(authorize))
        .merge(SwaggerUi::new("/swagger-ui").url("/api-doc/openapi.json", ApiDoc::document()))
        .with_state(AppState {
            settings,
            client,
            cache: auth::JwksCache::default(),
        })
}

pub(crate) async fn serve(
    router: Router,
    bind_addr: SocketAddr,
) -> Result<(), Box<dyn std::error::Error>> {
    let listener = tokio::net::TcpListener::bind(bind_addr).await?;
    println!("auth service listening on http://{bind_addr}");
    axum::serve(listener, router)
        .with_graceful_shutdown(shutdown_signal())
        .await?;
    Ok(())
}

async fn shutdown_signal() {
    let ctrl_c = async {
        tokio::signal::ctrl_c()
            .await
            .expect("failed to install Ctrl+C handler");
    };

    #[cfg(unix)]
    let terminate = async {
        tokio::signal::unix::signal(tokio::signal::unix::SignalKind::terminate())
            .expect("failed to install terminate handler")
            .recv()
            .await;
    };

    #[cfg(not(unix))]
    let terminate = std::future::pending::<()>();

    tokio::select! {
        _ = ctrl_c => {},
        _ = terminate => {},
    }
}

#[utoipa::path(
    get,
    path = "/health",
    tag = "auth",
    responses((status = 200, description = "Service is healthy", body = HealthResponse))
)]
async fn health() -> Json<HealthResponse> {
    Json(HealthResponse {
        ok: true,
        service: "fideslayer-auth-service",
    })
}

#[utoipa::path(
    post,
    path = "/v1/verify",
    tag = "auth",
    security(
        ("service_key" = []),
        ("bearer_auth" = [])
    ),
    responses(
        (status = 200, description = "Authenticated principal", body = auth::AuthenticatedPrincipal),
        (status = 401, description = "Missing or invalid credentials"),
        (status = 500, description = "Verification service failure")
    )
)]
async fn verify(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> Result<Json<auth::AuthenticatedPrincipal>, ServiceError> {
    auth::require_service_key(&headers, &state.settings)?;
    Ok(Json(
        auth::verify_bearer(&headers, &state.client, &state.settings, &state.cache).await?,
    ))
}

#[utoipa::path(
    post,
    path = "/v1/authorize",
    tag = "auth",
    request_body = authorization::AuthorizationRequest,
    security(
        ("service_key" = []),
        ("bearer_auth" = [])
    ),
    responses(
        (status = 200, description = "ABAC authorization decision", body = authorization::AuthorizationDecision),
        (status = 401, description = "Missing or invalid credentials"),
        (status = 500, description = "Verification service failure")
    )
)]
async fn authorize(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(request): Json<authorization::AuthorizationRequest>,
) -> Result<Json<authorization::AuthorizationDecision>, ServiceError> {
    auth::require_service_key(&headers, &state.settings)?;
    let subject =
        auth::verify_bearer(&headers, &state.client, &state.settings, &state.cache).await?;
    Ok(Json(authorization::evaluate(&subject, &request)))
}

#[cfg(test)]
#[path = "mod_tests.rs"]
mod tests;
