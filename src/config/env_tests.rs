use super::*;

#[test]
fn audiences_from_setting_trims_and_ignores_empty_entries() {
    let audiences = audiences_from_setting(" primary, ,\tsecondary\n, ").unwrap();

    assert_eq!(audiences, ["primary", "secondary"]);
}

#[test]
fn audiences_from_setting_rejects_only_blank_entries() {
    assert!(matches!(
        audiences_from_setting(" ,\t,\n "),
        Err(ServiceError::Configuration(message))
            if message == "AUTH0_AUDIENCES must contain at least one audience"
    ));
}

#[test]
fn non_blank_setting_uses_fallback_only_when_unset() {
    let fallback = "https://token.example";
    assert_eq!(
        non_blank_setting("GITHUB_OIDC_ISSUER", None, fallback).unwrap(),
        fallback
    );
    assert_eq!(
        non_blank_setting(
            "GITHUB_OIDC_ISSUER",
            Some("https://issuer.example".into()),
            fallback
        )
        .unwrap(),
        "https://issuer.example"
    );
}

#[test]
fn non_blank_setting_rejects_set_but_blank_value() {
    for value in ["", " \t\n"] {
        assert!(matches!(
            non_blank_setting("GITHUB_OIDC_AUDIENCE", Some(value.into()), "fallback"),
            Err(ServiceError::Configuration(message))
                if message == "GITHUB_OIDC_AUDIENCE must not be blank when set"
        ));
    }
}

#[test]
fn duration_from_setting_rejects_invalid_seconds() {
    for value in ["0", "five", "-1", "1.5", "18446744073709551616"] {
        assert!(matches!(
            duration_from_setting("AUTH0_JWKS_CACHE_TTL_SECONDS", value),
            Err(ServiceError::Configuration(message))
                if message.contains("AUTH0_JWKS_CACHE_TTL_SECONDS")
        ));
    }
}

#[test]
fn duration_from_setting_rejects_whitespace_only_value() {
    assert!(matches!(
        duration_from_setting("AUTH0_JWKS_CACHE_TTL_SECONDS", " \t\n "),
        Err(ServiceError::Configuration(message))
            if message.contains("AUTH0_JWKS_CACHE_TTL_SECONDS")
    ));
}

#[test]
fn duration_from_setting_accepts_positive_seconds() {
    for seconds in [1, 5, u64::MAX] {
        let duration =
            duration_from_setting("AUTH0_JWKS_REQUEST_TIMEOUT_SECONDS", &seconds.to_string())
                .unwrap();
        assert_eq!(duration, Duration::from_secs(seconds));
    }
}

#[test]
fn duration_from_setting_accepts_surrounding_whitespace() {
    let duration = duration_from_setting("AUTH0_JWKS_REQUEST_TIMEOUT_SECONDS", " \t5\n").unwrap();

    assert_eq!(duration, Duration::from_secs(5));
}

#[test]
fn first_non_blank_skips_whitespace_only_value_for_later_non_blank_value() {
    let values = [Some("   ".to_string()), Some("second".to_string())];
    assert_eq!(first_non_blank(values.into_iter()), Some("second".into()));
}

#[test]
fn first_non_blank_returns_none_when_all_values_are_blank_or_missing() {
    let values = [None, Some("".to_string()), Some("  \t\n".to_string())];
    assert_eq!(first_non_blank(values.into_iter()), None);
}

#[test]
fn first_non_blank_returns_first_non_blank_value() {
    for first in ["first", " \tfirst\n "] {
        let values = [None, Some(first.to_string()), Some("second".to_string())];
        assert_eq!(first_non_blank(values.into_iter()), Some(first.into()));
    }
}
