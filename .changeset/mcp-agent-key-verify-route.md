---
"auth-service": patch
---

The agent and key capability tests now call `POST /v1/verify` instead of the workspace membership and capability functions, so they cover the route that issues the principal.
