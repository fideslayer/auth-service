use std::collections::BTreeMap;

use jsonwebtoken::errors::{Error as JwtError, ErrorKind};
use serde::Deserialize;

/// A JWT error for the log. A claim parse error quotes the claim value, so it keeps only its kind.
pub(super) fn jwt_error_text(error: &JwtError) -> String {
    match error.kind() {
        ErrorKind::Json(json) => format!("claims JSON {:?} error", json.classify()),
        _ => error.to_string(),
    }
}

/// A non-string azp or gty claim becomes absent, so the token still decodes.
pub(super) fn lenient_claim_string<'de, D>(deserializer: D) -> Result<Option<String>, D::Error>
where
    D: serde::Deserializer<'de>,
{
    match serde_json::Value::deserialize(deserializer)? {
        serde_json::Value::String(value) => Ok(Some(value)),
        serde_json::Value::Null => Ok(None),
        other => {
            let claim_type = match other {
                serde_json::Value::Bool(_) => "boolean",
                serde_json::Value::Number(_) => "number",
                serde_json::Value::Array(_) => "array",
                _ => "object",
            };
            tracing::warn!(claim_type, "non-string azp/gty claim ignored");
            Ok(None)
        }
    }
}

/// A malformed roles claim becomes empty, so the token still decodes.
pub(super) fn lenient_workspace_roles<'de, D>(
    deserializer: D,
) -> Result<BTreeMap<String, String>, D::Error>
where
    D: serde::Deserializer<'de>,
{
    let claim = serde_json::Value::deserialize(deserializer)?;
    Ok(serde_json::from_value(claim).unwrap_or_else(|_| {
        tracing::warn!("malformed workspace_roles claim ignored");
        BTreeMap::new()
    }))
}
