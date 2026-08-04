# FidesLayer Auth Service

Standalone identity verification service for FidesLayer.

## Boundary

This repository owns:

- Auth0 issuer, audience, JWKS, algorithm, and registered-claim validation
- Trusted principal projection from verified JWTs
- The internal service-to-service verification API

FidesLayer continues to own product authorization: System membership, roles, ABAC, workspace access, and resource actions. The web app continues to own the browser Auth0 Universal Login redirect, PKCE callback, token cache, and bearer-token attachment.

## API

`GET /health` is public and returns the service health status.

`POST /v1/verify` requires:

- `Authorization: Bearer <Auth0 access token>`
- `X-Auth-Service-Key: <internal service key>`

A successful response is the trusted principal projection:

```json
{
  "user_id": "auth0|subject",
  "auth0_sub": "auth0|subject",
  "email": "person@example.com",
  "email_verified": true,
  "workspace_ids": ["workspace-id"]
}
```

Invalid service keys, malformed tokens, bad signatures, wrong issuer/audience, expired tokens, unsupported algorithms, and missing required claims are rejected.

## Product integration

The FidesLayer product API reaches this service through a private `AUTH_SERVICE_BASE_URL`
and shares the internal `AUTH_SERVICE_API_KEY`. The browser integration remains in
FidesLayer: it owns Auth0 Universal Login, the PKCE callback, token cache, and bearer-token
attachment. Passwordless Email remains the configured passwordless login experience.

For local setup, tests, Compose, container validation, Auth0 integration details, and
deployment conventions, see [CONTRIBUTING.md](CONTRIBUTING.md).
