---
"auth-service": minor
---

Add `IDP_USER_DELETION=none` so `DELETE /v1/account` skips the Auth0 Management API call for customer identity providers. The default `auth0` keeps current behavior.
