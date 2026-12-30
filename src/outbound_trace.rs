//! Outgoing HTTP headers that carry the current trace context (W3C traceparent).

use opentelemetry::{global, propagation::TextMapPropagator, Context};
use opentelemetry_http::HeaderInjector;
use tracing_opentelemetry::OpenTelemetrySpanExt;

pub(crate) fn trace_headers() -> reqwest::header::HeaderMap {
    let context = tracing::Span::current().context();
    global::get_text_map_propagator(|propagator| inject_trace_headers(&context, propagator))
}

/// Only `traceparent` leaves the service: `tracestate` can carry values set by upstream callers.
fn inject_trace_headers(
    context: &Context,
    propagator: &dyn TextMapPropagator,
) -> reqwest::header::HeaderMap {
    let mut headers = reqwest::header::HeaderMap::new();
    propagator.inject_context(context, &mut HeaderInjector(&mut headers));
    headers.remove("tracestate");
    headers
}

#[cfg(test)]
pub(crate) mod test_support {
    use std::future::Future;

    use opentelemetry::trace::TracerProvider;
    use opentelemetry::{
        global,
        trace::{SpanContext, SpanId, TraceContextExt, TraceFlags, TraceId, TraceState},
        Context,
    };
    use opentelemetry_sdk::{
        propagation::TraceContextPropagator,
        trace::{InMemorySpanExporter, SdkTracerProvider},
    };
    use tracing::Instrument;
    use tracing_opentelemetry::OpenTelemetrySpanExt;
    use tracing_subscriber::layer::SubscriberExt;

    /// Runs `future` in a span with a remote parent that carries `tracestate`, so an outgoing
    /// request has a `tracestate` to drop. The trace id is `4bf92f3577b34da6a3ce929d0e0e4736`.
    pub(crate) async fn in_upstream_trace<F: Future>(future: F) -> F::Output {
        global::set_text_map_propagator(TraceContextPropagator::new());
        let provider = SdkTracerProvider::builder()
            .with_simple_exporter(InMemorySpanExporter::default())
            .build();
        let subscriber = tracing_subscriber::registry()
            .with(tracing_opentelemetry::layer().with_tracer(provider.tracer("test")));
        let _guard = tracing::subscriber::set_default(subscriber);
        let state = TraceState::from_key_value([("vendor", "internal")]).unwrap();
        let parent = SpanContext::new(
            TraceId::from_hex("4bf92f3577b34da6a3ce929d0e0e4736").unwrap(),
            SpanId::from_hex("00f067aa0ba902b7").unwrap(),
            TraceFlags::SAMPLED,
            true,
            state,
        );
        let span = tracing::info_span!("upstream");
        let _ = span.set_parent(Context::new().with_remote_span_context(parent));
        future.instrument(span).await
    }
}

#[cfg(test)]
mod tests {
    use super::inject_trace_headers;
    use opentelemetry::{
        trace::{SpanContext, SpanId, TraceContextExt, TraceFlags, TraceId, TraceState},
        Context,
    };
    use opentelemetry_sdk::propagation::TraceContextPropagator;

    #[test]
    fn sends_only_traceparent() {
        let trace_id = TraceId::from_hex("4bf92f3577b34da6a3ce929d0e0e4736").unwrap();
        let span_id = SpanId::from_hex("00f067aa0ba902b7").unwrap();
        let state = TraceState::from_key_value([("vendor", "internal")]).unwrap();
        let parent = SpanContext::new(trace_id, span_id, TraceFlags::SAMPLED, true, state);
        let context = Context::new().with_remote_span_context(parent);
        let headers = inject_trace_headers(&context, &TraceContextPropagator::new());
        assert_eq!(
            headers.get("traceparent").unwrap(),
            "00-4bf92f3577b34da6a3ce929d0e0e4736-00f067aa0ba902b7-01"
        );
        assert_eq!(headers.len(), 1);
    }
}
