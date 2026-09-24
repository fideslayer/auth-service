mod account_status;
mod jwks;
mod principal;
mod verify;

pub use account_status::AccountStatus;
pub(crate) use jwks::JwksCache;
pub use principal::{AuthenticatedPrincipal, Clearance};
pub use verify::{require_service_key, verify_bearer};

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
#[path = "mod_tests.rs"]
mod tests;

#[cfg(test)]
#[path = "service_key_tests.rs"]
mod service_key_tests;

#[cfg(test)]
#[path = "scope_tests.rs"]
mod scope_tests;

#[cfg(test)]
#[path = "workspace_ids_tests.rs"]
mod workspace_ids_tests;
