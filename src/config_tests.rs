use std::time::Duration;

use super::*;

fn settings() -> Settings {
    Settings {
        bind_addr: "127.0.0.1:0".to_string(),
        issuer: "https://issuer.example/".to_string(),
        audiences: vec!["audience".to_string()],
        jwks_url: "https://issuer.example/.well-known/jwks.json".to_string(),
        jwks_json: Some("{\"keys\":[]}".to_string()),
        algorithm: "HS256".to_string(),
        service_api_key: "service-key".to_string(),
        management_client_id: None,
        management_client_secret: None,
        management_audience: None,
        jwks_cache_ttl: Duration::from_secs(300),
        jwks_request_timeout: Duration::from_secs(5),
        openfga_api_url: None,
        openfga_store_id: None,
        openfga_authorization_model_id: None,
    }
}

#[test]
fn startup_rejects_non_rs256_even_with_inline_jwks() {
    assert!(matches!(
        settings().validate_for_startup(),
        Err(ServiceError::Configuration(message)) if message.contains("RS256")
    ));
}
