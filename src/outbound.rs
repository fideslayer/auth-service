//! The one error type for outbound HTTP calls, and the fixed label of each upstream.

use std::{error::Error, fmt};

/// Fixed names of the upstream calls: logged in place of the request URL.
pub(crate) mod upstream {
    pub(crate) const AUTH0_JWKS: &str = "GET auth0 jwks";
    pub(crate) const GITHUB_JWKS: &str = "GET github-oidc jwks";
    pub(crate) const AUTH0_TOKEN: &str = "POST auth0 /oauth/token";
    pub(crate) const AUTH0_DELETE_USER: &str = "DELETE auth0 /api/v2/users/{id}";
    pub(crate) const RESEND_EMAILS: &str = "POST resend /emails";
    pub(crate) const REGISTRY_DELETE: &str = "DELETE hosted-registry /api/v1/workspaces/{id}";
}

/// A failed outbound call. It never holds the request URL (it can hold a user id),
/// and `Display` prints the full cause chain.
#[derive(Debug)]
pub(crate) struct OutboundError {
    upstream: &'static str,
    error: reqwest::Error,
}

impl OutboundError {
    pub(crate) fn new(upstream: &'static str, error: reqwest::Error) -> Self {
        Self {
            upstream,
            error: error.without_url(),
        }
    }

    /// `map_err` adapter for the calls to one upstream.
    pub(crate) fn at(upstream: &'static str) -> impl Fn(reqwest::Error) -> Self + Copy {
        move |error| Self::new(upstream, error)
    }

    pub(crate) fn upstream(&self) -> &'static str {
        self.upstream
    }
}

impl fmt::Display for OutboundError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.error)?;
        let mut cause = self.error.source();
        while let Some(error) = cause {
            // A JSON error message can quote the response body, which can hold a token.
            match error.downcast_ref::<serde_json::Error>() {
                Some(json) => write!(
                    f,
                    ": JSON {:?} error at line {} column {}",
                    json.classify(),
                    json.line(),
                    json.column()
                )?,
                None => write!(f, ": {error}")?,
            }
            cause = error.source();
        }
        Ok(())
    }
}

impl Error for OutboundError {}
