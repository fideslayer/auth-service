---
"auth-service": patch
---

Declare the OpenAPI date-time schema for `jiff::Timestamp` fields explicitly instead of through the `utoipa` `jiff_0_2` feature, which named jiff 0.2 while the crate uses jiff 1.x. The generated `openapi.json` is unchanged. Also pins the accepted RFC 3339 timestamp inputs in a unit test.
