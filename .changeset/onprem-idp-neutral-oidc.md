---
"auth-service": minor
---

OIDC settings are now IdP-neutral. `AUTH0_*` settings also read `OIDC_*` aliases, issuers may use http, and `AUTH0_JWT_ALGORITHM` accepts `RS256` or `ES256`. `GITHUB_OIDC_ENABLED=false` turns off GitHub Actions verification. The Dockerfile no longer sets default Auth0 issuer or JWKS values, so set `AUTH0_ISSUER` and a JWKS URL.
