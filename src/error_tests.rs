use axum::{body::to_bytes, response::IntoResponse};

use super::error::ServiceError;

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
    (status, serde_json::from_slice(&body).unwrap())
}

#[tokio::test]
async fn client_errors_preserve_their_public_contract() {
    let (status, body) =
        error_response(ServiceError::BadRequest("invalid filter".to_string())).await;
    assert_eq!(status, axum::http::StatusCode::BAD_REQUEST);
    assert_eq!(body, serde_json::json!({"error": "invalid filter"}));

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
        assert_eq!(body, serde_json::json!({"error": message}));
    }
}

#[tokio::test]
async fn internal_errors_are_redacted_from_public_responses() {
    let (status, body) =
        error_response(ServiceError::Configuration("secret value".to_string())).await;

    assert_eq!(status, axum::http::StatusCode::INTERNAL_SERVER_ERROR);
    assert_eq!(body, serde_json::json!({"error": "internal server error"}));
}

#[tokio::test]
async fn json_errors_are_redacted_from_public_responses() {
    let json_error = serde_json::from_str::<serde_json::Value>("{").unwrap_err();
    let (status, body) = error_response(ServiceError::Json(json_error)).await;

    assert_eq!(status, axum::http::StatusCode::INTERNAL_SERVER_ERROR);
    assert_eq!(body, serde_json::json!({"error": "internal server error"}));
}

#[tokio::test]
async fn database_errors_are_redacted_from_public_responses() {
    let (status, body) = error_response(ServiceError::Database(sqlx::Error::RowNotFound)).await;

    assert_eq!(status, axum::http::StatusCode::INTERNAL_SERVER_ERROR);
    assert_eq!(body, serde_json::json!({"error": "internal server error"}));
}

#[tokio::test]
async fn migration_errors_are_redacted_from_public_responses() {
    let error = sqlx::migrate::MigrateError::VersionMissing(42);
    let (status, body) = error_response(ServiceError::Migration(error)).await;

    assert_eq!(status, axum::http::StatusCode::INTERNAL_SERVER_ERROR);
    assert_eq!(body, serde_json::json!({"error": "internal server error"}));
}

#[tokio::test]
async fn http_errors_drop_the_request_url() {
    let error = reqwest::Client::new()
        .get("http://127.0.0.1:1/users/user-123?code=secret")
        .send()
        .await
        .unwrap_err();
    let error = ServiceError::from(error);
    let logged = format!("{error} {error:?}");
    assert!(!logged.contains("user-123"), "{logged}");
    assert!(!logged.contains("secret"), "{logged}");
}
