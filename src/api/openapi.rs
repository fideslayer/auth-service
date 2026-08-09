use utoipa::{
    openapi::security::{ApiKey, ApiKeyValue, Http, HttpAuthScheme, SecurityScheme},
    OpenApi,
};
use utoipa_swagger_ui::SwaggerUi;

use super::{account, authorize, health, relationships, verify};
use crate::{auth, authorization};

#[derive(OpenApi)]
#[openapi(
    paths(health::health, verify::verify, authorize::authorize, relationships::create_owner_relationship, account::delete_account),
    components(schemas(
        health::HealthResponse,
        auth::AuthenticatedPrincipal,
        authorization::AuthorizationRequest,
        authorization::ResourceAttributes,
        authorization::RequestContext,
        authorization::AuthorizationDecision,
        relationships::CreateOwnerRelationshipRequest,
        relationships::RelationshipWriteResponse,
    )),
    tags((name = "auth", description = "FidesLayer identity verification API"))
)]
pub(crate) struct ApiDoc;

impl ApiDoc {
    pub(crate) fn document() -> utoipa::openapi::OpenApi {
        let mut document = Self::openapi();
        let components = document.components.get_or_insert_with(Default::default);
        components.add_security_scheme(
            "service_key",
            SecurityScheme::ApiKey(ApiKey::Header(ApiKeyValue::new("X-Auth-Service-Key"))),
        );
        components.add_security_scheme(
            "bearer_auth",
            SecurityScheme::Http(Http::new(HttpAuthScheme::Bearer)),
        );
        document
    }

    pub(crate) fn swagger() -> SwaggerUi {
        SwaggerUi::new("/swagger-ui").url("/api-doc/openapi.json", Self::document())
    }
}
