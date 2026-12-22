---
"auth-service": patch
---

Request telemetry records the matched route (`http.route`, `unmatched` when none) instead of the request URI. An inbound `traceparent` no longer sets the parent of the request span: each request starts its own trace, and the caller's trace id is kept as `caller.trace_id`. Logged outbound HTTP errors no longer include the URL.
