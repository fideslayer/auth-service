//! Vendor-neutral OpenTelemetry setup for this service.

use std::time::Duration;

use axum::{
    extract::MatchedPath,
    http::{Request, Response},
};
use opentelemetry::{global, trace::TracerProvider as _};
use opentelemetry_appender_tracing::layer::OpenTelemetryTracingBridge;
use opentelemetry_http::HeaderExtractor;
use opentelemetry_otlp::{Protocol, WithExportConfig};
use opentelemetry_sdk::{logs::SdkLoggerProvider, trace::SdkTracerProvider, Resource};
use tower_http::trace::{DefaultOnResponse, OnResponse};
use tracing::{debug, field::Empty, info_span, Span};
use tracing_opentelemetry::OpenTelemetrySpanExt;
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt, EnvFilter, Layer};

/// Owns the process-wide providers and flushes pending spans and logs on drop.
pub struct TelemetryGuard {
    provider: Option<SdkTracerProvider>,
    logger_provider: Option<SdkLoggerProvider>,
}

impl Drop for TelemetryGuard {
    fn drop(&mut self) {
        if let Some(provider) = self.provider.take() {
            if let Err(error) = provider.shutdown() {
                eprintln!("OpenTelemetry shutdown failed: {error}");
            }
        }
        if let Some(logger_provider) = self.logger_provider.take() {
            if let Err(error) = logger_provider.shutdown() {
                eprintln!("OpenTelemetry log shutdown failed: {error}");
            }
        }
    }
}

/// Builds an inbound server span whose parent is the W3C context sent by the caller.
pub(crate) fn request_span<B>(request: &Request<B>) -> Span {
    let matched = request.extensions().get::<MatchedPath>();
    let span = info_span!(
        "request",
        method = %request.method(),
        version = ?request.version(),
        http.route = matched.map_or("unmatched", MatchedPath::as_str),
        url.path = Empty,
        http.response.status_code = Empty,
        otel.status_code = Empty,
    );
    if matched.is_none() {
        // Unknown routes keep their path, without the query string, so the log shows what was asked.
        span.record("url.path", request.uri().path());
    }
    global::get_text_map_propagator(|propagator| {
        if span
            .set_parent(propagator.extract(&HeaderExtractor(request.headers())))
            .is_err()
        {
            debug!("request span already had an OpenTelemetry parent");
        }
    });
    span
}

/// Records the response status on the request span; 5xx marks the span as an error.
///
/// 4xx stays unset, following the OpenTelemetry HTTP server convention.
pub(crate) fn record_response<B>(response: &Response<B>, latency: Duration, span: &Span) {
    let status = response.status();
    // i64, because tracing-opentelemetry exports u64 fields as strings.
    span.record("http.response.status_code", i64::from(status.as_u16()));
    if status.is_server_error() {
        span.record("otel.status_code", "ERROR");
    }
    DefaultOnResponse::default().on_response(response, latency, span);
}

/// Initializes structured logs and optional OTLP tracing and log export.
///
/// OTLP is enabled only when a standard OTLP endpoint variable is configured.
/// The service does not depend on Grafana, a collector vendor, or a hosted
/// backend.
pub fn init(service_name: &'static str) -> Result<TelemetryGuard, Box<dyn std::error::Error>> {
    let filter = EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("info"));
    let fmt_layer = tracing_subscriber::fmt::layer().with_target(false);
    global::set_text_map_propagator(opentelemetry_sdk::propagation::TraceContextPropagator::new());

    if otlp_enabled() {
        let resource = Resource::builder().with_service_name(service_name).build();
        let exporter = opentelemetry_otlp::SpanExporter::builder()
            .with_http()
            .with_protocol(Protocol::HttpBinary)
            .with_timeout(Duration::from_secs(5))
            .build()?;
        let provider = SdkTracerProvider::builder()
            .with_resource(resource.clone())
            .with_batch_exporter(exporter)
            .build();
        let log_exporter = opentelemetry_otlp::LogExporter::builder()
            .with_http()
            .with_protocol(Protocol::HttpBinary)
            .with_timeout(Duration::from_secs(5))
            .build()?;
        let logger_provider = SdkLoggerProvider::builder()
            .with_resource(resource)
            .with_batch_exporter(log_exporter)
            .build();
        // The exporter's own HTTP and OpenTelemetry logs must not be exported,
        // or a failing export would feed itself.
        let log_layer = OpenTelemetryTracingBridge::new(&logger_provider).with_filter(
            EnvFilter::new("info,opentelemetry=off,opentelemetry_sdk=off,opentelemetry_otlp=off,reqwest=off,hyper=off,hyper_util=off,h2=off"),
        );
        let tracer = provider.tracer(service_name);
        global::set_tracer_provider(provider.clone());
        tracing_subscriber::registry()
            .with(filter)
            .with(fmt_layer)
            .with(tracing_opentelemetry::layer().with_tracer(tracer))
            .with(log_layer)
            .try_init()?;
        Ok(TelemetryGuard {
            provider: Some(provider),
            logger_provider: Some(logger_provider),
        })
    } else {
        tracing_subscriber::registry()
            .with(filter)
            .with(fmt_layer)
            .try_init()?;
        Ok(TelemetryGuard {
            provider: None,
            logger_provider: None,
        })
    }
}

fn otlp_enabled() -> bool {
    [
        "OTEL_EXPORTER_OTLP_ENDPOINT",
        "OTEL_EXPORTER_OTLP_TRACES_ENDPOINT",
    ]
    .iter()
    .any(|key| std::env::var_os(key).is_some_and(|value| !value.is_empty()))
}
