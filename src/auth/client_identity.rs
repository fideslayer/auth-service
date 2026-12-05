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

pub(super) fn credential_type(
    gty: Option<&str>,
    azp: Option<&str>,
    web_client_id: Option<&str>,
) -> Option<CredentialType> {
    if gty == Some("client-credentials") {
        return Some(CredentialType::ApiToken);
    }
    match (azp, web_client_id) {
        (Some(azp), Some(web)) if azp == web => Some(CredentialType::Session),
        (Some(_), Some(_)) => Some(CredentialType::ApiToken),
        _ => None,
    }
}
