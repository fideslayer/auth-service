# Architecture

FidesLayer Auth Service is a small standalone boundary between the FidesLayer product API and Auth0.

```mermaid
flowchart LR
    ProductAPI["FidesLayer product API"] -->|private HTTP<br/>service key + bearer token| API["api/<br/>HTTP routes and OpenAPI"]
    API --> Auth["auth/<br/>JWT verification and trusted subject projection"]
    API --> Policy["authorization/<br/>ABAC Policy Engine"]
    API --> Workspaces["workspaces/<br/>Postgres canonical workspace and membership store"]
    Auth -->|remote JWKS| Auth0["Auth0 tenant"]
    Policy -->|subject + action + resource + context| Decision["allow / deny decision"]
    API --> Config["config.rs<br/>environment contract"]
    API --> Errors["error.rs<br/>HTTP error mapping"]
```

## Source layout

- `src/main.rs` — executable entrypoint only; it calls `run()` from the library crate.
- `src/lib.rs` — shared service runtime, process startup and dependency wiring, and generated API contract support.
- `src/bin/generate-openapi.rs` — writes the checked-in `openapi.json` contract for Auth Service consumers.
- `src/api/mod.rs` — API module facade and route composition only.
- `src/api/state.rs` — shared application state for handlers.
- `src/api/openapi.rs` — OpenAPI and Swagger UI configuration.
- `src/api/health.rs` — public health handler.
- `src/api/verify.controller.rs` — authenticated principal verification HTTP handler.
- `src/api/verify.service.rs` — authenticated principal verification business logic.
- `src/api/verify_capabilities.rs` — MCP capability derivation for a verified principal.
- `src/api/authorize.rs` — ABAC authorization decision handler.
- `src/api/github_actions.rs` — GitHub Actions OIDC token verification handler.
- `src/api/user_capabilities.rs` — custom-agent capability profile read and replace handlers.
- `src/api/account.rs` — account deletion handler.
- `src/registry_cleanup/` — deletes the hosted registry data of the workspaces that account deletion removes.
- `src/api/workspaces.rs` — private Workspace and membership management handlers, split across `src/api/workspaces/`.
- `src/api/workspace_roles.rs` — service-only lookup of a user's active workspace roles for the Auth0 post-login Action.
- `src/api/server.rs` — listener startup and graceful shutdown.
- `src/api/*_tests.rs` — API route behavior tests colocated with their handlers.
- `src/auth/mod.rs` — authentication module facade and public exports.
- `src/auth/principal.rs` — trusted `AuthenticatedPrincipal` projection type.
- `src/auth/verify.rs` — bearer extraction, JWT verification, and principal projection.
- `src/auth/service_key.rs` — `X-Auth-Service-Key` validation.
- `src/invitation_email/` — invitation email through Resend, else SMTP.
- `src/auth/keycloak_tests.rs` — Keycloak-shaped (ES256, slashless issuer) token tests.
- `src/auth/github_oidc.rs` — GitHub Actions OIDC token verification and its claims type.
- `src/auth/account_status.rs` — `AccountStatus` projection type.
- `src/auth/jwks.rs` — inline-test or remote JWKS loading and key lookup.
- `src/auth/mod_tests.rs` — authentication behavior tests colocated with the module facade.
- `src/authorization/mod.rs` — ABAC evaluator and public authorization module exports.
- `src/authorization/mod_tests.rs` — authorization evaluator behavior tests.
- `src/authorization/request.rs` — `AuthorizationRequest` input type.
- `src/authorization/resource.rs` — `ResourceAttributes` input type.
- `src/authorization/context.rs` — request context attributes.
- `src/authorization/decision.rs` — authorization decision and reason codes.
- `src/authorization/grants.rs` — grant resource, action and scope types.
- `src/authorization/grant_rules.rs` — person, agent and key grant evaluation.
- `src/authorization/grant_presets.rs` — the grant sets behind each workspace preset.
- `src/authorization/workspace_action.rs` — workspace action types and their allow rules.
- `src/workspaces/mod.rs` — workspace and membership store facade and public exports.
- `src/workspaces/postgres.rs` — Postgres migration-backed workspace repository, with its parts in `src/workspaces/postgres/`.
- `src/workspaces/in_memory/` — test-only in-memory workspace repository.
- `src/user_capabilities/` — custom-agent capability profile store, with Postgres and test-only in-memory repositories.
- `src/config.rs` — environment-backed startup settings and validation, with its parts in `src/config/`.
- `src/clock.rs` — stable serialization of API timestamps.
- `src/telemetry.rs` — vendor-neutral OpenTelemetry setup.
- `src/error.rs` — service errors, their HTTP response mapping and the error codes.
- `src/error/framework.rs` — the same error body for the answers that the framework writes.
- `src/error/response.rs` — the error body and its trace code.
- `src/request_span.rs` — the trace of the inbound request.
- `infra/` — deployment and Auth0 infrastructure contracts, separate from application code.

## Ownership boundary

This service is the authentication and authorization trust boundary. It validates Auth0 identity, projects verified subject attributes, and owns or invokes the ABAC Policy Engine. The Policy Engine evaluates `subject`, `action`, `resource`, and `context` attributes and returns a structured decision.

The FidesLayer product API is the policy enforcement point. It supplies trusted resource and request-context attributes and enforces the decision; it must not maintain a second, divergent copy of the ABAC rules. Product resources such as Systems, Flows, Runs, Evidence, ownership, classification, and environment remain in the product data store. The browser application remains responsible for Universal Login, PKCE, token caching, and bearer-token attachment.

The service exposes a public `GET /health` and private verification, authorization, GitHub Actions verification, custom-agent capability, account, workspace, workspace-role, and membership endpoints. All private endpoints require the bearer token and `X-Auth-Service-Key`. Workspace and membership state is canonical in Postgres, migrated through the versioned `migrations/` directory at startup. Auth0 workspace claims are retained only as compatibility projections; authorization checks derive their workspace IDs and owner roles from persisted active memberships. `/v1/authorize` returns an allow/deny decision without exposing policy internals.
