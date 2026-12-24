use super::{
    account, authorize, github_actions, health, user_capabilities, verify_controller,
    workspace_grants, workspace_roles, workspaces,
};
use crate::{
    auth, authorization,
    user_capabilities::UserCapabilityProfile,
    workspaces::{Workspace, WorkspaceMembership, WorkspaceRole},
};
use utoipa::{
    openapi::{
        security::{ApiKey, ApiKeyValue, Http, HttpAuthScheme, SecurityScheme},
        ContentBuilder, Ref, RefOr, ResponseBuilder,
    },
    OpenApi,
};
use utoipa_swagger_ui::SwaggerUi;

use super::registry_token;

#[derive(OpenApi)]
#[openapi(paths(health::health,verify_controller::verify,github_actions::verify_github_actions,authorize::authorize,user_capabilities::get_profile,user_capabilities::replace_profile,workspaces::list_workspaces,workspaces::get_workspace,workspaces::create_workspace,workspaces::update_workspace,workspaces::set_registry_url,workspaces::archive_workspace,workspaces::provision_default_workspace,workspaces::list_memberships,workspaces::create_membership,workspaces::update_membership,workspaces::delete_membership,workspaces::check_workspace_action,workspaces::workspace_existence,registry_token::issue_registry_token,workspace_grants::list_grants,workspace_grants::create_grant,workspace_grants::delete_grant,workspace_grants::reset_member_access,workspace_grants::put_agent,workspace_grants::delete_agent,registry_token::registry_token_jwks,workspace_roles::list_workspace_roles,account::delete_account),components(schemas(crate::error::ErrorResponse,workspace_roles::WorkspaceRolesRequest,workspace_roles::WorkspaceRolesResponse,health::HealthResponse,auth::AuthenticatedPrincipal,auth::GithubActionsClaims,auth::AccountStatus,authorization::AuthorizationRequest,authorization::AuthorizationDecision,authorization::ResourceAttributes,authorization::RequestContext,UserCapabilityProfile,user_capabilities::ReplaceUserCapabilityProfileRequest,Workspace,WorkspaceMembership,WorkspaceRole,workspaces::CreateWorkspaceRequest,workspaces::UpdateWorkspaceRequest,workspaces::SetRegistryUrlRequest,workspaces::UpdateMembershipRequest,workspaces::CreateMembershipRequest,workspaces::CreateMembershipResponse,workspaces::InvitationResponse,workspaces::DefaultWorkspaceResponse,workspaces::CheckWorkspaceActionRequest,workspaces::WorkspaceActionDecision,workspaces::WorkspaceExistenceRequest,workspaces::WorkspaceExistence,workspaces::WorkspaceExistenceResponse,registry_token::RegistryTokenResponse,workspace_grants::GrantRequest,workspace_grants::GrantResponse,workspace_grants::GrantListResponse,workspace_grants::schema_enums::PrincipalKindName,workspace_grants::schema_enums::ActionName,workspace_grants::schema_enums::ResourceTypeName,workspace_grants::schema_enums::EnvironmentName,workspace_grants::AgentModeRequest,workspace_grants::AgentModeResponse,authorization::WorkspaceAction)),tags((name="auth",description="FidesLayer identity verification API"),(name="custom agent",description="Authenticated user Custom Agent capability profiles"),(name="workspaces",description="Persisted workspace metadata and PostgreSQL-backed memberships")))]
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
        // Every route answers its errors with ErrorResponse, so document that once here.
        let body = ContentBuilder::new()
            .schema(Some(Ref::from_schema_name("ErrorResponse")))
            .build();
        let error = ResponseBuilder::new()
            .description("Error with an optional hint and trace_id")
            .content("application/json", body.clone())
            .build();
        for item in document.paths.paths.values_mut() {
            for operation in [
                &mut item.get,
                &mut item.post,
                &mut item.put,
                &mut item.patch,
                &mut item.delete,
            ]
            .into_iter()
            .flatten()
            {
                // A JsonBody route can also answer 400, 413, 415 or 422 for a bad body.
                if operation.request_body.is_some() {
                    for status in ["400", "413", "415", "422"] {
                        operation
                            .responses
                            .responses
                            .entry(status.to_string())
                            .or_insert_with(|| error.clone().into());
                    }
                }
                let responses = &mut operation.responses.responses;
                for (status, response) in responses.iter_mut() {
                    if let RefOr::T(response) = response {
                        if status.starts_with(['4', '5']) && response.content.is_empty() {
                            response
                                .content
                                .insert("application/json".to_string(), body.clone().into());
                        }
                    }
                }
                responses
                    .entry("default".to_string())
                    .or_insert_with(|| error.clone().into());
            }
        }
        document
    }
    pub(crate) fn swagger() -> SwaggerUi {
        SwaggerUi::new("/swagger-ui").url("/api-doc/openapi.json", Self::document())
    }
}
