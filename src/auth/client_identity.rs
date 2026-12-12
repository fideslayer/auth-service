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

/// Takes the cleaned client id, so an unsafe azp never gets a type.
pub(super) fn credential_type(
    gty: Option<&str>,
    client_id: Option<&str>,
    web_client_id: Option<&str>,
) -> Option<CredentialType> {
    if gty == Some("client-credentials") {
        return Some(CredentialType::ApiToken);
    }
    match (client_id, web_client_id) {
        (Some(id), Some(web)) if id == web => Some(CredentialType::Session),
        _ => None,
    }
}
