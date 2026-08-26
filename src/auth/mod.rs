mod jwks;
mod principal;
mod verify;

pub(crate) use jwks::JwksCache;
pub use principal::{AccountStatus, AuthenticatedPrincipal};
pub use verify::{require_service_key, verify_bearer};

#[cfg(test)]
#[path = "account_status_tests.rs"]
mod account_status_tests;

#[cfg(test)]
#[path = "mod_tests.rs"]
mod tests;
