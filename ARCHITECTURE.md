# Architecture

FidesLayer Auth Service is a small standalone boundary between the FidesLayer product API and Auth0.

```mermaid
flowchart LR
    ProductAPI["FidesLayer product API"] -->|private HTTP<br/>service key + bearer token| API["api.rs<br/>HTTP routes and OpenAPI"]
    API --> Auth["auth/<br/>JWT verification and principal projection"]
    Auth -->|remote JWKS| Auth0["Auth0 tenant"]
    API --> Config["config.rs<br/>environment contract"]
    API --> Errors["error.rs<br/>HTTP error mapping"]
```

## Source layout

- `src/main.rs` — process startup and dependency wiring only.
- `src/api.rs` — HTTP routes, application state, OpenAPI metadata, and server startup.
- `src/auth/mod.rs` — bearer-token validation, service-key validation, and trusted principal projection.
- `src/auth/jwks.rs` — inline-test or remote JWKS loading and key lookup.
- `src/auth/tests.rs` — authentication behavior tests colocated with the authentication module.
- `src/config.rs` — environment-backed startup settings and validation.
- `src/error.rs` — service errors and their HTTP response mapping.
- `infra/` — deployment and Auth0 infrastructure contracts, separate from application code.

## Ownership boundary

This service authenticates requests and projects verified identity claims. The FidesLayer product API remains responsible for workspace access, roles, ABAC, and resource authorization. The browser application remains responsible for Universal Login, PKCE, token caching, and bearer-token attachment.

The service exposes a public `GET /health` endpoint and a private `POST /v1/verify` endpoint. `/v1/verify` must remain reachable only by trusted internal callers and requires both the bearer token and `X-Auth-Service-Key`.
