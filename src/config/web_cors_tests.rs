use super::*;
use crate::{config::Settings, log_capture::capture_logs};

#[test]
fn each_bad_origin_is_logged_with_its_value_and_trace_ids() {
    let (logs, _guard) = capture_logs();
    let bad = [
        "*",
        "https://*.example.test",
        "https://slash.example.test/",
        "app.example.test",
        "ftp://files.example.test",
    ];
    let value = format!(
        "https://ok.example.test, http://localhost:5173,{}",
        bad.join(",")
    );

    assert_eq!(
        from_setting(&value),
        ["https://ok.example.test", "http://localhost:5173"]
    );

    let text = logs.text();
    for entry in bad {
        assert!(text.contains(&format!("entry {entry:?} is not")), "{text}");
    }
    assert_eq!(
        text.matches("configuration error").count(),
        bad.len(),
        "{text}"
    );
    assert!(
        text.contains("trace_id=") && text.contains("span_id="),
        "{text}"
    );
    assert!(!text.contains("allows no origin"), "{text}");
}

#[test]
fn a_credential_in_a_rejected_origin_is_not_logged() {
    let (logs, _guard) = capture_logs();
    assert!(from_setting("https://user:hunter2@app.example.test").is_empty());
    let text = logs.text();
    assert!(
        text.contains("app.example.test") && !text.contains("hunter2"),
        "{text}"
    );
}

#[test]
fn an_empty_list_is_logged() {
    let (logs, _guard) = capture_logs();
    assert!(from_setting(" , ").is_empty());
    let text = logs.text();
    assert!(
        text.contains("allows no origin") && text.contains("trace_id="),
        "{text}"
    );
}

#[test]
fn startup_settings_read_the_allowed_origins() {
    let keys = [
        "AUTH_SERVICE_DATABASE_URL",
        "AUTH0_ISSUER",
        "AUTH0_AUDIENCE",
        "AUTH0_JWKS_URL",
        "AUTH_SERVICE_API_KEY",
        KEY,
    ];
    for (key, value) in [
        (
            "AUTH_SERVICE_DATABASE_URL",
            "postgres://localhost/auth-service",
        ),
        ("AUTH0_ISSUER", "https://issuer.example/"),
        ("AUTH0_AUDIENCE", "audience"),
        (
            "AUTH0_JWKS_URL",
            "https://issuer.example/.well-known/jwks.json",
        ),
        ("AUTH_SERVICE_API_KEY", "service-key"),
        (KEY, "https://app.example.test"),
    ] {
        std::env::set_var(key, value);
    }
    let settings = Settings::from_env();
    // Remove what this test set, so other tests in the process do not see it.
    for key in keys {
        std::env::remove_var(key);
    }
    assert_eq!(
        settings.unwrap().web_cors_allowed_origins,
        ["https://app.example.test"]
    );
}

#[test]
fn plain_http_is_accepted_only_for_loopback() {
    let (logs, _guard) = capture_logs();
    let kept =
        from_setting("http://localhost:5173, http://127.0.0.1:3000, http://app.example.test");
    assert_eq!(kept, ["http://localhost:5173", "http://127.0.0.1:3000"]);
    assert!(
        logs.text()
            .contains("entry \"http://app.example.test\" is not"),
        "{}",
        logs.text()
    );
}
