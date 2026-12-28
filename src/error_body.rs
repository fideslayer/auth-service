//! The JSON body of every error response, and the trace id it carries.

use opentelemetry::trace::TraceContextExt;
use serde::Serialize;
use tracing_opentelemetry::OpenTelemetrySpanExt;
use utoipa::ToSchema;

/// Body of every `ServiceError` response.
#[derive(Debug, Serialize, ToSchema)]
pub struct ErrorResponse {
    pub(crate) error: String,
    /// Next step for the caller. Only the errors a person can act on carry one.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) hint: Option<&'static str>,
    /// Finds the trace and logs of this request: the trace id, or a random code logged with the error.
    pub(crate) trace_id: String,
}

pub(crate) fn current_trace_id() -> Option<String> {
    let context = tracing::Span::current().context();
    let span_context = context.span().span_context().clone();
    span_context
        .is_valid()
        .then(|| span_context.trace_id().to_string())
}
