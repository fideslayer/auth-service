use super::CredentialType;

/// Safe characters for a client id, the same set the registry accepts.
pub(super) fn safe_client_id(azp: Option<&str>) -> Option<String> {
    azp.filter(|value| {
        !value.is_empty()
            && value
                .bytes()
                .all(|byte| byte.is_ascii_alphanumeric() || b"-_.:@|".contains(&byte))
    })
    .map(str::to_owned)
}

/// Keycloak client-credentials tokens carry no `gty`: they have a `client_id` claim and a
/// `service-account-<client>` name as `sub` or `preferred_username`.
pub(super) fn is_service_account(
    sub: &str,
    client_id: Option<&str>,
    preferred_username: Option<&str>,
) -> bool {
    const PREFIX: &str = "service-account-";
    client_id.is_some()
        && (sub.starts_with(PREFIX) || preferred_username.is_some_and(|n| n.starts_with(PREFIX)))
}

/// Takes the cleaned client id, so an unsafe azp never gets a type.
pub(super) fn credential_type(
    gty: Option<&str>,
    service_account: bool,
    client_id: Option<&str>,
    web_client_id: Option<&str>,
) -> Option<CredentialType> {
    if gty == Some("client-credentials") || service_account {
        return Some(CredentialType::ApiToken);
    }
    match (client_id, web_client_id) {
        (Some(id), Some(web)) if id == web => Some(CredentialType::Session),
        _ => None,
    }
}
