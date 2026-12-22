//! Trace and span ids of the current span, for log lines and error responses.

use opentelemetry::trace::TraceContextExt;
use tracing_opentelemetry::OpenTelemetrySpanExt;

/// `(trace_id, span_id)` in hex; `None` when the span belongs to no trace (no exporter set).
pub(crate) fn current_trace_ids() -> (Option<String>, Option<String>) {
    let context = tracing::Span::current().context();
    let span = context.span();
    let ids = span.span_context();
    (
        ids.is_valid().then(|| ids.trace_id().to_string()),
        ids.is_valid().then(|| ids.span_id().to_string()),
    )
}
