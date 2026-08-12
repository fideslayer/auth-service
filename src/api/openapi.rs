use super::{account, authorize, health, relationships, verify_controller, workspaces};
use crate::{
    auth, authorization,
    workspaces::{Workspace, WorkspaceMembership, WorkspaceRole},
};
use utoipa::{
    openapi::security::{ApiKey, ApiKeyValue, Http, HttpAuthScheme, SecurityScheme},
    OpenApi,
};
use utoipa_swagger_ui::SwaggerUi;

#[derive(OpenApi)]
#[openapi(paths(health::health,verify_controller::verify,authorize::authorize,relationships::create_owner_relationship,workspaces::list_workspaces,workspaces::get_workspace,workspaces::create_workspace,workspaces::update_workspace,workspaces::archive_workspace,workspaces::provision_default_workspace,workspaces::list_access_grants,workspaces::replace_access_grant,workspaces::delete_access_grant,workspaces::list_memberships,workspaces::create_membership,workspaces::update_membership,workspaces::delete_membership,account::delete_account),components(schemas(health::HealthResponse,auth::AuthenticatedPrincipal,authorization::AuthorizationRequest,authorization::ResourceAttributes,authorization::RequestContext,authorization::AuthorizationDecision,relationships::CreateOwnerRelationshipRequest,relationships::RelationshipWriteResponse,Workspace,WorkspaceMembership,WorkspaceRole,workspaces::access_grants::WorkspacePermission,workspaces::access_grants::UpsertWorkspaceAccessGrantRequest,workspaces::access_grants::WorkspaceAccessGrant,workspaces::access_grants::WorkspaceAccessGrantsResponse,workspaces::CreateWorkspaceRequest,workspaces::UpdateWorkspaceRequest,workspaces::UpsertMembershipRequest,workspaces::DefaultWorkspaceResponse)),tags((name="auth",description="FidesLayer identity verification API"),(name="workspaces",description="Persisted workspace metadata with OpenFGA-authoritative access grants")))]
pub(crate) struct ApiDoc;
impl ApiDoc {
    pub(crate) fn document() -> utoipa::openapi::OpenApi {
        let mut document = Self::openapi();
        let components = document.components.get_or_insert_with(Default::default);
        components.add_security_scheme(
            "service_key",
            SecurityScheme::ApiKey(ApiKey::Header(ApiKeyValue::new("x-auth-service-key"))),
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
