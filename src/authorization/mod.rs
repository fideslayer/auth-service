use crate::{
    auth::AuthenticatedPrincipal,
    authorization::decision::{allow, deny},
};

pub mod context;
pub mod decision;
pub(crate) mod openfga;
pub mod request;
pub mod resource;

pub use context::RequestContext;
pub use decision::AuthorizationDecision;
pub use request::AuthorizationRequest;
pub use resource::ResourceAttributes;

pub fn evaluate(
    subject: &AuthenticatedPrincipal,
    request: &AuthorizationRequest,
) -> AuthorizationDecision {
    if request.action.trim().is_empty()
        || request.resource.resource_type.trim().is_empty()
        || request.resource.resource_id.trim().is_empty()
        || request.resource.workspace_id.trim().is_empty()
        || (resource::is_environment_prompt_library(&request.resource.resource_type)
            && request.resource.resource_id != request.resource.workspace_id)
    {
        return deny("invalid_authorization_input");
    }
    if openfga::relation_for_action(&request.resource.resource_type, &request.action).is_none() {
        return deny("unsupported_relationship_action");
    }
    let _openfga_object = openfga::canonical_resource(
        &request.resource.resource_type,
        &request.resource.resource_id,
    );
    if subject.account_status.as_deref().unwrap_or("active") != "active" {
        return deny("subject_inactive");
    }
    if request.context.mfa_required && !subject.mfa_verified {
        return deny("mfa_required");
    }
    if !resource::is_environment_prompt_library(&request.resource.resource_type)
        && request.resource.environment.as_deref() == Some("production")
        && (subject.clearance.as_deref() != Some("restricted") || !subject.mfa_verified)
    {
        return deny("production_change_requires_restricted_mfa");
    }
    if !resource::is_environment_prompt_library(&request.resource.resource_type) {
        if let Some(classification) = request.resource.classification.as_deref() {
            let subject_clearance = subject.clearance.as_deref().unwrap_or("public");
            if clearance_rank(subject_clearance) < clearance_rank(classification) {
                return deny("insufficient_clearance");
            }
        }
    }

    allow()
}

fn clearance_rank(value: &str) -> u8 {
    match value {
        "public" => 0,
        "internal" => 1,
        "confidential" => 2,
        "restricted" => 3,
        _ => 0,
    }
}

#[cfg(test)]
#[path = "openfga_tests.rs"]
mod openfga_tests;

#[cfg(test)]
#[path = "mod_tests.rs"]
mod tests;
