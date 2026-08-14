use super::{
    account, authorize, health, relationships, user_capabilities, verify_controller, workspaces,
};
use crate::{
    auth, authorization,
    user_capabilities::UserCapabilityProfile,
    workspaces::{Workspace, WorkspaceMembership, WorkspaceRole},
};
use utoipa::{
    openapi::security::{ApiKey, ApiKeyValue, Http, HttpAuthScheme, SecurityScheme},
    OpenApi,
};
use utoipa_swagger_ui::SwaggerUi;

#[derive(OpenApi)]
#[openapi(paths(health::health,verify_controller::verify,authorize::authorize,relationships::create_owner_relationship,user_capabilities::get_profile,user_capabilities::replace_profile,workspaces::list_workspaces,workspaces::get_workspace,workspaces::create_workspace,workspaces::update_workspace,workspaces::archive_workspace,workspaces::provision_default_workspace,workspaces::list_memberships,workspaces::create_membership,workspaces::update_membership,workspaces::delete_membership,workspaces::invitations::list,workspaces::invitations::create,workspaces::invitations::revoke,workspaces::invitations::accept,account::delete_account),components(schemas(health::HealthResponse,auth::AuthenticatedPrincipal,authorization::AuthorizationRequest,authorization::AuthorizationDecision,authorization::ResourceAttributes,authorization::RequestContext,UserCapabilityProfile,user_capabilities::ReplaceUserCapabilityProfileRequest,Workspace,WorkspaceMembership,WorkspaceRole,workspaces::CreateWorkspaceRequest,workspaces::UpdateWorkspaceRequest,workspaces::UpsertMembershipRequest,workspaces::invitations::CreateInvitationRequest,workspaces::DefaultWorkspaceResponse)),tags((name="auth",description="FidesLayer identity verification API"),(name="custom agent",description="Authenticated user Custom Agent capability profiles"),(name="workspaces",description="Persisted workspace metadata with OpenFGA-authoritative memberships")))]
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
