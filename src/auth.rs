use axum::http::{header, HeaderMap};
use jsonwebtoken::{
    decode, decode_header,
    jwk::{Jwk, JwkSet},
    DecodingKey, Validation,
};
use serde::{Deserialize, Serialize};

use crate::{error::ServiceError, settings::Settings};

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct AuthenticatedPrincipal {
    pub user_id: String,
    pub auth0_sub: String,
    pub email: Option<String>,
    pub email_verified: bool,
    pub workspace_ids: Vec<String>,
}

#[derive(Debug, Deserialize)]
struct JwtClaims {
    sub: String,
    email: Option<String>,
    #[serde(default)]
    email_verified: bool,
    #[serde(default, rename = "https://fideslayer.com/workspace_ids")]
    workspace_ids: Vec<String>,
}

pub fn require_service_key(headers: &HeaderMap, settings: &Settings) -> Result<(), ServiceError> {
    let provided = headers
        .get("x-auth-service-key")
        .and_then(|value| value.to_str().ok())
        .ok_or(ServiceError::Unauthorized)?;
    if provided != settings.service_api_key {
        return Err(ServiceError::Unauthorized);
    }
    Ok(())
}

pub async fn verify_bearer(
    headers: &HeaderMap,
    client: &reqwest::Client,
    settings: &Settings,
) -> Result<AuthenticatedPrincipal, ServiceError> {
    let token = bearer_token(headers)?;
    let algorithm = settings.algorithm()?;
    let token_header = decode_header(token).map_err(|_| ServiceError::Unauthorized)?;
    if token_header.alg != algorithm {
        return Err(ServiceError::Unauthorized);
    }
    let kid = token_header.kid.ok_or(ServiceError::Unauthorized)?;
    let jwks = load_jwks(client, settings).await?;
    let jwk = jwk_by_key_id(&jwks, &kid).ok_or(ServiceError::Unauthorized)?;
    let key = DecodingKey::from_jwk(jwk).map_err(|_| ServiceError::Unauthorized)?;
    let mut validation = Validation::new(algorithm);
    validation.set_required_spec_claims(&["exp", "iss", "aud", "sub"]);
    validation.validate_nbf = true;
    validation.set_audience(&[settings.audience.as_str()]);
    validation.set_issuer(&[settings.issuer.as_str()]);
    let data =
        decode::<JwtClaims>(token, &key, &validation).map_err(|_| ServiceError::Unauthorized)?;
    Ok(AuthenticatedPrincipal {
        user_id: data.claims.sub.clone(),
        auth0_sub: data.claims.sub,
        email: data.claims.email,
        email_verified: data.claims.email_verified,
        workspace_ids: data.claims.workspace_ids,
    })
}

fn bearer_token(headers: &HeaderMap) -> Result<&str, ServiceError> {
    let value = headers
        .get(header::AUTHORIZATION)
        .and_then(|header_value| header_value.to_str().ok())
        .map(str::trim)
        .ok_or(ServiceError::Unauthorized)?;
    value
        .strip_prefix("Bearer ")
        .map(str::trim)
        .filter(|token| !token.is_empty())
        .ok_or(ServiceError::Unauthorized)
}

async fn load_jwks(client: &reqwest::Client, settings: &Settings) -> Result<JwkSet, ServiceError> {
    if let Some(jwks_json) = settings
        .jwks_json
        .as_ref()
        .filter(|value| !value.trim().is_empty())
    {
        return serde_json::from_str(jwks_json).map_err(ServiceError::from);
    }
    if settings.jwks_url.trim().is_empty() {
        return Err(ServiceError::Configuration(
            "AUTH0_JWKS_URL is required".to_string(),
        ));
    }
    client
        .get(&settings.jwks_url)
        .send()
        .await?
        .error_for_status()?
        .json::<JwkSet>()
        .await
        .map_err(ServiceError::from)
}

fn jwk_by_key_id<'jwks>(jwks: &'jwks JwkSet, kid: &str) -> Option<&'jwks Jwk> {
    jwks.keys
        .iter()
        .find(|jwk| jwk.common.key_id.as_deref() == Some(kid))
}

#[cfg(test)]
mod tests {
    use chrono::{Duration, Utc};
    use jsonwebtoken::{encode, Algorithm, EncodingKey, Header};
    use serde_json::json;

    use super::*;

    const ISSUER: &str = "https://fideslayer-test.auth0.com/";
    const AUDIENCE: &str = "fideslayer-api";
    const KID: &str = "fideslayer-test-key";
    const SECRET: &[u8] = b"fideslayer-test-secret-with-enough-entropy";

    fn settings() -> Settings {
        Settings {
            bind_addr: "127.0.0.1:0".to_string(),
            issuer: ISSUER.to_string(),
            audience: AUDIENCE.to_string(),
            jwks_url: "https://fideslayer-test.auth0.com/.well-known/jwks.json".to_string(),
            jwks_json: Some(
                json!({"keys": [{"kty": "oct", "kid": KID, "alg": "HS256", "k": "ZmlkZXNsYXllci10ZXN0LXNlY3JldC13aXRoLWVub3VnaC1lbnRyb3B5"}]}).to_string(),
            ),
            algorithm: "HS256".to_string(),
            service_api_key: "service-test-key".to_string(),
        }
    }

    fn jwt(audience: &str, lifetime: i64) -> String {
        let mut header = Header::new(Algorithm::HS256);
        header.kid = Some(KID.to_string());
        encode(
            &header,
            &json!({
                "sub": "auth0|ofek",
                "aud": audience,
                "iss": ISSUER,
                "exp": (Utc::now() + Duration::seconds(lifetime)).timestamp(),
                "email": "ofek@example.com",
                "email_verified": true,
                "https://fideslayer.com/workspace_ids": ["workspace-main"]
            }),
            &EncodingKey::from_secret(SECRET),
        )
        .expect("test jwt")
    }

    #[tokio::test]
    async fn verified_token_projects_principal() {
        let mut headers = HeaderMap::new();
        headers.insert(
            "authorization",
            format!("Bearer {}", jwt(AUDIENCE, 300)).parse().unwrap(),
        );
        let principal = verify_bearer(&headers, &reqwest::Client::new(), &settings())
            .await
            .expect("verified token");
        assert_eq!(principal.user_id, "auth0|ofek");
        assert_eq!(principal.email.as_deref(), Some("ofek@example.com"));
        assert_eq!(principal.workspace_ids, vec!["workspace-main"]);
    }

    #[tokio::test]
    async fn invalid_token_is_rejected() {
        let mut headers = HeaderMap::new();
        headers.insert(
            "authorization",
            format!("Bearer {}", jwt("wrong-api", 300)).parse().unwrap(),
        );
        assert!(matches!(
            verify_bearer(&headers, &reqwest::Client::new(), &settings()).await,
            Err(ServiceError::Unauthorized)
        ));
    }
}
