//! Typed Rust client generated from the FidesLayer Auth Service OpenAPI contract.

/// Generated operation clients and contract types.
#[allow(
    clippy::double_must_use,
    clippy::match_single_binding,
    clippy::redundant_field_names,
    missing_docs
)]
pub mod generated;

/// Creates a client configured with the required bearer token and service key.
///
/// Auth Service's private operations require both credentials. The caller token
/// is transmitted as `Authorization: Bearer <token>` and the service key as
/// `X-Auth-Service-Key`.
pub fn authenticated_client(
    base_url: impl Into<String>,
    bearer_token: impl AsRef<str>,
    service_key: impl Into<String>,
) -> generated::HttpClient {
    generated::HttpClient::new()
        .with_base_url(base_url)
        .with_header("Authorization", format!("Bearer {}", bearer_token.as_ref()))
        .with_header("X-Auth-Service-Key", service_key)
}

#[cfg(test)]
#[path = "lib_tests.rs"]
mod lib_tests;
