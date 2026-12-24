mod account_status;
mod claim_parsing;
mod client_identity;
mod github_oidc;
mod jwks;
mod principal;
mod profile_claims;
mod service_key;
mod verify;

pub use account_status::AccountStatus;
pub use github_oidc::{verify_github_actions_token, GithubActionsClaims};
pub(crate) use jwks::JwksCache;
pub use principal::{AuthenticatedPrincipal, Clearance, CredentialType};
pub use service_key::require_service_key;
pub use verify::verify_bearer;

#[cfg(test)]
#[path = "account_status_tests.rs"]
mod account_status_tests;

#[cfg(test)]
#[path = "clearance_tests.rs"]
mod clearance_tests;

#[cfg(test)]
#[path = "email_tests.rs"]
mod email_tests;

#[cfg(test)]
#[path = "mfa_verified_tests.rs"]
mod mfa_verified_tests;

#[cfg(test)]
#[path = "department_plan_tests.rs"]
mod department_plan_tests;

#[cfg(test)]
#[path = "mod_tests.rs"]
mod tests;

#[cfg(test)]
#[path = "profile_claims_tests.rs"]
mod profile_claims_tests;

#[cfg(test)]
#[path = "issuer_tests.rs"]
mod issuer_tests;

#[cfg(test)]
#[path = "service_key_tests.rs"]
mod service_key_tests;

#[cfg(test)]
#[path = "scope_tests.rs"]
mod scope_tests;

#[cfg(test)]
#[path = "workspace_ids_tests.rs"]
mod workspace_ids_tests;

#[cfg(test)]
#[path = "github_oidc_tests.rs"]
pub(crate) mod github_oidc_tests;

#[cfg(test)]
#[path = "github_oidc_rejection_tests.rs"]
mod github_oidc_rejection_tests;

#[cfg(test)]
mod keycloak_tests;
#[cfg(test)]
mod log_privacy_tests;
