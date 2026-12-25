---
"auth-service": patch
---

Send the W3C traceparent header on outgoing Auth0 JWKS requests and on invitation email requests. Invitation emails no longer send tracestate, because they go to an outside service.
