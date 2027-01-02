use axum::http::HeaderMap;
use jsonwebtoken::{decode, decode_header, Algorithm, Validation};
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

use super::{
    claim_parsing::jwt_error_text,
    jwks::{decoding_key_for_kid, github_source},
    verify::bearer_token,
    JwksCache,
};
use crate::{config::Settings, error::ServiceError};

/// Verified claims of a GitHub Actions OIDC ID token.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize, ToSchema)]
pub struct GithubActionsClaims {
    pub repository: String,
    pub repository_id: String,
    pub repository_owner: String,
    pub repository_owner_id: String,
    pub sha: String,
    #[serde(rename = "ref")]
    pub git_ref: String,
    pub event_name: String,
    pub workflow_ref: String,
    pub run_id: String,
}

pub async fn verify_github_actions_token(
    headers: &HeaderMap,
    client: &reqwest::Client,
    settings: &Settings,
    cache: &JwksCache,
) -> Result<GithubActionsClaims, ServiceError> {
    if !settings.github_oidc.enabled {
        return Err(ServiceError::Unauthorized);
    }
    let token = bearer_token(headers)?;
    let token_header = decode_header(token).map_err(|_| ServiceError::Unauthorized)?;
    if token_header.alg != Algorithm::RS256 {
        return Err(ServiceError::Unauthorized);
    }
    let kid = token_header.kid.ok_or(ServiceError::Unauthorized)?;
    let key = decoding_key_for_kid(client, &github_source(settings), cache, &kid).await?;
    let mut validation = Validation::new(Algorithm::RS256);
    validation.set_required_spec_claims(&["exp", "iss", "aud", "sub"]);
    validation.validate_nbf = true;
    validation.set_audience(&[settings.github_oidc.audience.as_str()]);
    validation.set_issuer(&[settings.github_oidc.issuer.as_str()]);
    let data = decode::<GithubActionsClaims>(token, &key, &validation).map_err(|error| {
        tracing::warn!(error = %jwt_error_text(&error), "github actions jwt verification failed");
        ServiceError::Unauthorized
    })?;
    Ok(data.claims)
}
