---
"auth-service": patch
---

The test of a revoked machine subject now calls `POST /v1/verify` instead of the workspace membership function, so it covers the route that issues the principal.
