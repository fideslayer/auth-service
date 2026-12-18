---
"auth-service": minor
---

With `IDP_USER_DELETION=none`, `DELETE /v1/account` now removes the user's memberships, default-workspace link and capability profile from this service, then returns 204. The identity-provider account stays for the IdP admin to remove. With `IDP_USER_DELETION=auth0` the behaviour is unchanged.
