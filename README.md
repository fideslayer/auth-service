# FidesLayer Auth Service

Standalone identity verification service for FidesLayer.

## Boundary

This repository owns:

- Auth0 issuer, audience, JWKS, algorithm, and registered-claim validation
- Trusted principal projection from verified JWTs
- The internal service-to-service verification API

FidesLayer continues to own product authorization: System membership, roles, ABAC, workspace access, and resource actions. The web app continues to own the browser Auth0 Universal Login redirect, PKCE callback, token cache, and bearer-token attachment.

## API

Interactive API documentation is available from the running service:

- Swagger UI: `http://127.0.0.1:8788/swagger-ui/`
- OpenAPI JSON: `http://127.0.0.1:8788/api-doc/openapi.json`

The documented `POST /v1/verify` operation reflects the internal service key
and bearer-token headers required by the verification boundary.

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

Production validation is restricted to `RS256`. Remote JWKS responses are cached
for `AUTH0_JWKS_CACHE_TTL_SECONDS` (default 300 seconds), refreshed when an
unknown key ID is encountered, and bounded by `AUTH0_JWKS_REQUEST_TIMEOUT_SECONDS`
(default 5 seconds). Inline JWKS is for tests only.

## Product integration

The FidesLayer product API reaches this service through a private `AUTH_SERVICE_BASE_URL`
and shares the internal `AUTH_SERVICE_API_KEY`. The browser integration remains in
FidesLayer: it owns Auth0 Universal Login, the PKCE callback, token cache, and bearer-token
attachment. Passwordless Email remains the configured passwordless login experience.

## Repository layout

- `src/` — executable service code organized by responsibility; see [ARCHITECTURE.md](ARCHITECTURE.md).
- `infra/` — Auth0/OpenTofu and deployment-facing infrastructure contracts.
- `compose.yml` and `Dockerfile` — local and container runtime entrypoints.
- `.github/` — CI and release workflows.

For local setup, tests, Compose, container validation, Auth0 integration details, and
deployment conventions, see [CONTRIBUTING.md](CONTRIBUTING.md).
