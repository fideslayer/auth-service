use axum::{body::to_bytes, response::IntoResponse};

use super::error::ServiceError;

const UNAUTHORIZED_HINT: &str = "Sign in again, or check the credentials you send, then retry.";
const NOT_FOUND_HINT: &str = "Check the path and the ids in it against the API contract.";
const INTERNAL_HINT: &str = "Retry later. If it repeats, contact support with the trace_id.";

async fn error_response(error: ServiceError) -> (axum::http::StatusCode, serde_json::Value) {
    let label = format!("{error:?}");
    let response = error.into_response();
    assert_eq!(
        response.headers().get(axum::http::header::CONTENT_TYPE),
        Some(&axum::http::HeaderValue::from_static("application/json")),
        "error case {label} must send a JSON content type"
    );
    let status = response.status();
    let body = to_bytes(response.into_body(), usize::MAX).await.unwrap();
    let mut body: serde_json::Value = serde_json::from_slice(&body).unwrap();
    // With no recording trace, every error still carries a random trace code.
    let trace_id = body.as_object_mut().unwrap().remove("trace_id");
    assert!(trace_id.and_then(|id| id.as_str().map(|id| id.len() == 32)) == Some(true));
    (status, body)
}

#[tokio::test]
async fn client_errors_preserve_their_public_contract() {
    let (status, body) =
        error_response(ServiceError::BadRequest("invalid filter".to_string())).await;
    assert_eq!(status, axum::http::StatusCode::BAD_REQUEST);
    assert_eq!(
        body,
        serde_json::json!({"error": "invalid filter", "hint": "Fix the request as the error says, then retry."})
    );

    let (status, body) = error_response(ServiceError::Conflict("already exists".to_string())).await;
    assert_eq!(status, axum::http::StatusCode::CONFLICT);
    assert_eq!(body, serde_json::json!({"error": "already exists"}));
}

#[tokio::test]
async fn fixed_client_errors_preserve_their_public_contract() {
    for (error, status, message) in [
        (
            ServiceError::Unauthorized,
            axum::http::StatusCode::UNAUTHORIZED,
            "unauthorized",
        ),
        // The refusal reason reaches the log only; the body is the plain 401.
        (
            ServiceError::TokenRejected("bad header"),
            axum::http::StatusCode::UNAUTHORIZED,
            "unauthorized",
        ),
        (
            ServiceError::Forbidden,
            axum::http::StatusCode::FORBIDDEN,
            "forbidden",
        ),
        (
            ServiceError::NotFound,
            axum::http::StatusCode::NOT_FOUND,
            "not found",
        ),
    ] {
        let (actual_status, body) = error_response(error).await;
        assert_eq!(actual_status, status);
        let expected = match actual_status {
            axum::http::StatusCode::UNAUTHORIZED => {
                serde_json::json!({"error": message, "hint": UNAUTHORIZED_HINT})
            }
            axum::http::StatusCode::NOT_FOUND => {
                serde_json::json!({"error": message, "hint": NOT_FOUND_HINT})
            }
            _ => serde_json::json!({"error": message}),
        };
        assert_eq!(body, expected);
    }
}

#[tokio::test]
async fn internal_errors_are_redacted_from_public_responses() {
    let (status, body) =
        error_response(ServiceError::Configuration("secret value".to_string())).await;

    assert_eq!(status, axum::http::StatusCode::INTERNAL_SERVER_ERROR);
    assert_eq!(
        body,
        serde_json::json!({"error": "internal server error", "hint": INTERNAL_HINT})
    );
}

#[tokio::test]
async fn json_errors_are_redacted_from_public_responses() {
    let json_error = serde_json::from_str::<serde_json::Value>("{").unwrap_err();
    let (status, body) = error_response(ServiceError::Json(json_error)).await;

    assert_eq!(status, axum::http::StatusCode::INTERNAL_SERVER_ERROR);
    assert_eq!(
        body,
        serde_json::json!({"error": "internal server error", "hint": INTERNAL_HINT})
    );
}

#[tokio::test]
async fn database_errors_are_redacted_from_public_responses() {
    let (status, body) = error_response(ServiceError::Database(sqlx::Error::RowNotFound)).await;

    assert_eq!(status, axum::http::StatusCode::INTERNAL_SERVER_ERROR);
    assert_eq!(
        body,
        serde_json::json!({"error": "internal server error", "hint": INTERNAL_HINT})
    );
}

#[tokio::test]
async fn migration_errors_are_redacted_from_public_responses() {
    let error = sqlx::migrate::MigrateError::VersionMissing(42);
    let (status, body) = error_response(ServiceError::Migration(error)).await;

    assert_eq!(status, axum::http::StatusCode::INTERNAL_SERVER_ERROR);
    assert_eq!(
        body,
        serde_json::json!({"error": "internal server error", "hint": INTERNAL_HINT})
    );
}
