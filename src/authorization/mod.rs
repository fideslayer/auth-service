use crate::{
    auth::{AccountStatus, AuthenticatedPrincipal, Clearance},
    authorization::decision::{allow, deny},
};

pub mod context;
pub mod decision;

// shortcut: no caller reads grants yet, the repository and wiring PR removes this
// shortcut: presets are built by the grant routes PR, which removes this
#[cfg_attr(not(test), expect(dead_code))]
pub(crate) mod grant_presets;
// shortcut: agent and key principals have no request path yet, the agent route PR removes this
#[cfg_attr(not(test), expect(dead_code))]
pub(crate) mod grant_rules;
// shortcut: the grant routes PR calls the grant rules beyond the access check, then this goes
#[cfg_attr(not(test), expect(dead_code))]
pub(crate) mod grants;

pub mod request;
pub mod resource;
mod workspace_action;

pub use context::RequestContext;
pub use decision::AuthorizationDecision;
pub use request::AuthorizationRequest;
pub use resource::{Environment, ResourceAttributes};
pub(crate) use workspace_action::{workspace_action_allowed, WorkspaceAction};

pub fn evaluate(
    subject: &AuthenticatedPrincipal,
    request: &AuthorizationRequest,
) -> AuthorizationDecision {
    if request.resource.resource_type.trim().is_empty()
        || request.resource.resource_id.trim().is_empty()
        || request.resource.workspace_id.trim().is_empty()
    {
        return deny("invalid_authorization_input");
    }
    if subject.account_status != AccountStatus::Active {
        return deny("subject_inactive");
    }
    if request.context.mfa_required && !subject.mfa_verified {
        return deny("mfa_required");
    }
    if request.resource.environment == Some(Environment::Production)
        && (subject.clearance != Some(Clearance::Restricted) || !subject.mfa_verified)
    {
        return deny("production_change_requires_restricted_mfa");
    }
    if let Some(classification) = request.resource.classification {
        let subject_clearance = subject.clearance.unwrap_or(Clearance::Public);
        if subject_clearance.rank() < classification.rank() {
            return deny("insufficient_clearance");
        }
    }

    allow()
}

#[cfg(test)]
#[path = "mod_tests.rs"]
mod tests;
