---
"auth-service": patch
---

A refused CORS preflight is now logged, and its answer carries an `x-trace-id` header. At startup, each `WEB_CORS_ALLOWED_ORIGINS` entry that is not an exact `http(s)` origin is ignored with a warning, and an empty list is logged.
