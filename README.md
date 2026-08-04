# FidesLayer Auth Service

Standalone identity verification service for FidesLayer.

## Boundary

This repository owns:

- Auth0 issuer, audience, JWKS, algorithm, and registered-claim validation
- Trusted principal projection from verified JWTs
- The internal service-to-service verification API
- Auth-service runtime configuration, container packaging, Compose, CI, and image release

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

## Configuration

Copy `.env.example` to `.env` for local work. Never commit `.env`, provider credentials, client secrets, or production service keys.

Required runtime variables:

- `AUTH_SERVICE_BIND_ADDR`
- `AUTH_SERVICE_API_KEY`
- `AUTH0_ISSUER`
- `AUTH0_AUDIENCE`
- `AUTH0_JWKS_URL`
- `AUTH0_JWT_ALGORITHM` — production must be `RS256`

`AUTH0_JWKS_JSON` is an inline-JWKS test override only. It must not be used in production.

The product API integration uses these separate variables:

- `AUTH_SERVICE_BASE_URL` — private URL of this service
- `AUTH_SERVICE_API_KEY` — injected into the product API and this service

The browser integration remains in FidesLayer and uses:

- `VITE_AUTH0_DOMAIN`
- `VITE_AUTH0_CLIENT_ID`
- `VITE_AUTH0_AUDIENCE`
- `VITE_AUTH0_EMAIL_CONNECTION` — normally `email` for Passwordless Email

## Local development

```sh
cp .env.example .env
# fill AUTH_SERVICE_API_KEY and AUTH0_AUDIENCE
cargo test --locked
cargo clippy --all-targets --all-features -- -D warnings
cargo run
```

For Compose:

```sh
cp .env.example .env
docker compose up --build
curl http://127.0.0.1:8788/health
```

## Deployment

The CI workflow validates formatting, tests, clippy, and the container build. Version tags publish the container to GHCR as `ghcr.io/fideslayer/auth-service`.

Production deployment must provide the required variables through the deployment secret manager. Keep the service on a private network reachable by the FidesLayer API; do not expose `/v1/verify` publicly. Use a long random `AUTH_SERVICE_API_KEY`, rotate it through coordinated API/service deployment, and keep Auth0 production validation on RS256 with remote JWKS.

## Auth0 tenant contract

The Auth0 tenant must expose an API/resource server whose audience matches `AUTH0_AUDIENCE` and the browser's `VITE_AUTH0_AUDIENCE`. The browser SPA must be allowed to use the configured callback URL, logout URL, and web origin. Passwordless Email is a tenant/application configuration concern and is not represented by committed secrets in this repository.
