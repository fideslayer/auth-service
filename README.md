# FidesLayer Auth Service

Standalone identity verification service for FidesLayer.

## Boundary

This repository owns:

- Auth0 issuer, audience, JWKS, algorithm, and registered-claim validation
- Trusted principal projection from verified JWTs
- Subject attributes used by the ABAC Policy Engine
- The internal service-to-service verification and authorization APIs

The Auth Service is the authentication and authorization trust boundary. It owns or invokes the ABAC Policy Engine. The Product API supplies trusted resource and request-context attributes and enforces the returned decision; it must not keep a second copy of the ABAC rules. The browser application continues to own Universal Login, PKCE, token caching, and bearer-token attachment.

## API

Interactive API documentation is available from the running service:

- Swagger UI: `http://127.0.0.1:8788/swagger-ui/`
- OpenAPI JSON: `http://127.0.0.1:8788/api-doc/openapi.json`

The documented `POST /v1/verify` and `POST /v1/authorize` operations reflect the internal service key and bearer-token headers required by the verification boundary.

`GET /health` is public. `POST /v1/verify` returns the trusted principal projection. `POST /v1/authorize` verifies the same bearer token, evaluates the ABAC request, and returns a decision without exposing policy internals to the caller:

```json
{
  "allow": false,
  "policy_id": "fideslayer.abac.v1",
  "reason_code": "workspace_membership_required"
}
```

The authorization request contains `subject` attributes derived from the verified token, plus trusted `action`, `resource`, and `context` attributes supplied by the Product API. The resource and context are never accepted from a browser-facing caller.

A successful verification response is the trusted principal projection:

```json
{
  "user_id": "auth0|subject",
  "auth0_sub": "auth0|subject",
  "email": "person@example.com",
  "email_verified": true,
  "workspace_ids": ["workspace-id"],
  "department": "security",
  "plan": "enterprise",
  "clearance": "internal",
  "account_status": "active",
  "mfa_verified": true
}
```

Invalid service keys, malformed tokens, bad signatures, wrong issuer/audience, expired tokens, unsupported algorithms, and missing required claims are rejected.

## Integration tests

The API integration suite exercises the real Axum `Router` and HTTP contract for all endpoints. It uses deterministic, locally signed HS256 JWT fixtures and an inline JWKS fixture only in tests; production remains restricted to RS256 and remote JWKS validation.

The suite covers public health behavior, HTTP methods, service-key and bearer-token boundaries, JWT signature/issuer/audience/expiration/algorithm/required-claim failures, principal projection, malformed request validation, ABAC allow decisions, and baseline ABAC deny reasons.

Run it with:

```bash
cargo test --locked
```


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
