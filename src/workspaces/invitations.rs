/// Trims and lowercases an invitation email. Returns `None` unless it has exactly one `@`
/// with a non-empty local part and domain.
pub(crate) fn normalize_email(raw: &str) -> Option<String> {
    let email = raw.trim().to_lowercase();
    let mut parts = email.split('@');
    match (parts.next(), parts.next(), parts.next()) {
        (Some(local), Some(domain), None) if !local.is_empty() && !domain.is_empty() => Some(email),
        _ => None,
    }
}
