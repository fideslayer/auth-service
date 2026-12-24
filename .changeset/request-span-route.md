---
"auth-service": patch
---

Request telemetry records the matched route (`http.route`, `unmatched` when none) instead of the request URI. An inbound `traceparent` no longer sets the parent of the request span: each request starts its own trace, and the caller's trace id is kept as `caller.trace_id` and as a span link. Logs no longer carry claim values or the invitee address. The warning for a kept identity-provider user still names its subject. Logged outbound HTTP errors name a fixed upstream label and the cause chain, never the URL. Error bodies add `trace_id`, and responses add a `traceresponse` header, when traces are exported.
