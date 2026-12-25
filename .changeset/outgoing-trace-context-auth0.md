---
"auth-service": patch
---

Propagate the W3C traceparent header on outgoing Auth0 JWKS and management API requests. `DELETE /v1/account` now runs the hosted registry deletes of the user's workspaces at the same time, at most four at once, so one slow registry call no longer delays the others.
