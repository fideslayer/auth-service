# Architecture

FidesLayer Auth Service is a small standalone boundary between the FidesLayer product API and Auth0.

```mermaid
flowchart LR
    ProductAPI["FidesLayer product API"] -->|private HTTP<br/>service key + bearer token| API["api.rs<br/>HTTP routes and OpenAPI"]
    API --> Auth["auth/<br/>JWT verification and trusted subject projection"]
    API --> Policy["authorization.rs<br/>ABAC Policy Engine"]
    API --> Workspaces["workspaces/<br/>Postgres canonical workspace and membership store"]
    Auth -->|remote JWKS| Auth0["Auth0 tenant"]
    Policy -->|subject + action + resource + context| Decision["allow / deny decision"]
    API --> Config["config.rs<br/>environment contract"]
    API --> Errors["error.rs<br/>HTTP error mapping"]
```

## Source layout

- `src/main.rs` — process startup and dependency wiring only.
- `src/api/mod.rs` — API module facade and route composition only.
- `src/api/state.rs` — shared application state for handlers.
- `src/api/openapi.rs` — OpenAPI and Swagger UI configuration.
- `src/api/health.rs` — public health handler.
- `src/api/verify.controller.rs` — authenticated principal verification HTTP handler.
- `src/api/verify.service.rs` — authenticated principal verification business logic.
- `src/api/authorize.rs` — ABAC authorization decision handler.
- `src/api/relationships.rs` — resource owner relationship write handler.
- `src/api/account.rs` — account deletion handler.
- `src/api/workspaces.rs` — private Workspace and membership management handlers.
- `src/api/server.rs` — listener startup and graceful shutdown.
- `src/api/*_tests.rs` — API route behavior tests colocated with their handlers.
- `src/auth/mod.rs` — authentication module facade and public exports.
- `src/auth/principal.rs` — trusted `AuthenticatedPrincipal` projection type.
- `src/auth/verify.rs` — service-key validation, bearer extraction, JWT verification, and principal projection.
- `src/auth/jwks.rs` — inline-test or remote JWKS loading and key lookup.
- `src/auth/mod_tests.rs` — authentication behavior tests colocated with the module facade.
- `src/authorization/mod.rs` — ABAC evaluator and public authorization module exports.
- `src/authorization/mod_tests.rs` — authorization evaluator behavior tests.
- `src/authorization/request.rs` — `AuthorizationRequest` input type.
- `src/authorization/resource.rs` — `ResourceAttributes` input type.
- `src/authorization/context.rs` — request context attributes.
- `src/authorization/decision.rs` — authorization decision and reason codes.
- `src/authorization/openfga.rs` — OpenFGA relationship check and write requests.
- `src/workspaces/mod.rs` — Postgres migration-backed workspace repository and test-only in-memory repository.
- `src/config.rs` — environment-backed startup settings and validation.
- `src/telemetry.rs` — vendor-neutral OpenTelemetry setup.
- `src/error.rs` — service errors and their HTTP response mapping.
- `infra/` — deployment and Auth0 infrastructure contracts, separate from application code.

## Ownership boundary

This service is the authentication and authorization trust boundary. It validates Auth0 identity, projects verified subject attributes, and owns or invokes the ABAC Policy Engine. The Policy Engine evaluates `subject`, `action`, `resource`, and `context` attributes and returns a structured decision.

The FidesLayer product API is the policy enforcement point. It supplies trusted resource and request-context attributes and enforces the decision; it must not maintain a second, divergent copy of the ABAC rules. Product resources such as Systems, Flows, Runs, Evidence, ownership, classification, and environment remain in the product data store. The browser application remains responsible for Universal Login, PKCE, token caching, and bearer-token attachment.

The service exposes a public `GET /health` and private verification, authorization, resource-owner, account, workspace, and membership endpoints. All private endpoints require the bearer token and `X-Auth-Service-Key`. Workspace and membership state is canonical in Postgres, migrated through the versioned `migrations/` directory at startup. Auth0 workspace claims are retained only as compatibility projections; authorization checks derive their workspace IDs and owner roles from persisted active memberships. `/v1/authorize` returns an allow/deny decision without exposing policy internals.
