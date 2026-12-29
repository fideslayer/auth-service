# FidesLayer Auth Service

Standalone identity verification service for FidesLayer.

## Boundary

This repository owns:

- OIDC issuer (bundled Keycloak, customer IdP, or Auth0), audience, JWKS, algorithm, and registered-claim validation
- Trusted principal projection from verified JWTs
- Subject attributes used by the ABAC Policy Engine
- Canonical persisted Workspace identity, membership roles, and authorization
- The internal service-to-service verification and authorization APIs

The Auth Service is the authentication and authorization trust boundary. It owns or invokes the ABAC Policy Engine. The Product API supplies trusted resource and request-context attributes and enforces the returned decision; it must not keep a second copy of the ABAC rules. The browser application continues to own Universal Login, PKCE, token caching, and bearer-token attachment.

## API

Interactive API documentation is available from the running service:

- Swagger UI: `http://127.0.0.1:8788/swagger-ui/`
- OpenAPI JSON: `http://127.0.0.1:8788/api-doc/openapi.json`

The checked-in [`openapi.json`](openapi.json) is generated from the same route
annotations used by the running service. Refresh it after API changes with:

```bash
cargo run --locked --bin generate-openapi
```

The documented `POST /v1/verify` and `POST /v1/authorize` operations reflect the internal service key and bearer-token headers required by the verification boundary.

### Typed Rust client

[`client/`](client/) is the checked-in, publishable `fideslayer-auth-service-client`
crate generated from `openapi.json`. It provides typed request/response models and
an HTTP client for all documented operations. Use its `authenticated_client` helper
for private endpoints: it sends both `Authorization: Bearer <token>` and the required
`X-Auth-Service-Key` header. Regenerate and verify client drift with:

```bash
cargo install openapi-to-rust --version 0.12.1 --locked
./scripts/generate-auth-service-client.sh
./scripts/check-auth-service-client.sh
```

### User Custom Agent capabilities

`GET` and `PUT` requests to `/v1/me/custom-agent/capabilities` are self-service bearer-token operations for the signed-in user's requested Custom Agent profile. They deliberately do **not** accept a user ID, role, workspace, scope, or arbitrary attribute claim. The complete request body is limited to the allowlisted capabilities `read` and `write`:

```json
{"requested_capabilities":["read","write"]}
```

The profile is persisted per verified JWT subject. Unsupported values are rejected by schema validation and duplicate values are rejected with `400`. A request never grants authority: it only records user intent. For Registry/Gateway callers, trusted `POST /v1/verify` returns `effective_custom_agent_capabilities`, the intersection of requested capabilities and verified bearer scopes (`fideslayer:read` / `fideslayer:write`). It never projects an unrequested capability or an unverified scope.

### Workspaces

All workspace routes are private service-to-service endpoints: callers must send both
an Authorization bearer token and the X-Auth-Service-Key internal service key. Workspace identity and
membership are stored in Postgres; the service runs the versioned migrations in
`migrations/` on startup and requires `AUTH_SERVICE_DATABASE_URL`.

- `GET` / `POST` `/v1/workspaces` list the authenticated user's persisted workspaces or create one. Creation makes the authenticated creator an `owner`.
- `POST` `/v1/workspaces/default` idempotently provisions the authenticated user's default `My workspace` workspace and reports whether it was created.
- `GET` / `PATCH` `/v1/workspaces/{workspace_id}` reads an accessible workspace or updates it as an owner.
- `POST /v1/workspaces/{workspace_id}/archive` archives an owner-managed workspace; it is never destructively deleted.
- `GET` / `POST` `/v1/workspaces/{workspace_id}/memberships` lists memberships for a member or adds one as an owner.
- `PATCH` / `DELETE` `/v1/workspaces/{workspace_id}/memberships/{user_id}` updates or removes a membership as an owner. The service rejects removal or demotion of the last owner.

`DELETE /v1/account` deletes the user in Auth0 when `IDP_USER_DELETION=auth0`. With `IDP_USER_DELETION=none` (on-prem IdP) it removes the user's memberships, default-workspace link, and capability profile from this service and returns 204; the IdP account stays for the IdP admin to remove. Before any local row goes, it calls `DELETE /api/v1/workspaces/{workspace_id}` on the hosted registry for each workspace that the user solely owns, with the user's ordinary registry token, because the registry checks the delete right with this service. A workspace with its own registry URL is not called. If the hosted registry still fails on its one attempt, the service logs an `error` line `registry_delete_failed` with the workspace id so an operator can retry by hand, and the account deletion continues: a registry outage does not block it. Without `REGISTRY_TOKEN_SIGNING_KEY`, or with invalid registry token settings, the registry call is skipped and logged.

The `https://fideslayer.com/*` claims are optional, so tokens from Keycloak or another OIDC IdP work without them: workspace ids and roles come from the service database by `sub`. A token counts as an API token (client credentials) when `gty` is `client-credentials`, or when it has a `client_id` claim and a `service-account-*` `sub` or `preferred_username` (the Keycloak shape).

An Auth0 `https://fideslayer.com/workspace_ids` claim may remain in a token for compatibility, but it is not an authorization source. Every local workspace membership check, including `/v1/authorize` and resource-owner relationship writes, is derived from persisted memberships. Archived workspaces are excluded from authorization and cannot be mutated.

`GET /health` is public. `POST /v1/verify` returns the trusted principal projection, including the current persisted workspace membership IDs. `POST /v1/authorize` verifies the same bearer token, loads its persisted memberships, evaluates the ABAC request, and returns a decision without exposing policy internals to the caller:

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

Run the repository's locked test command with:

```bash
cargo nextest run --locked
```


Production validation accepts `RS256` or `ES256` (`AUTH0_JWT_ALGORITHM`). Every `AUTH0_*` setting also reads an `OIDC_*` alias (for example `OIDC_ISSUER`) that wins when set. Issuers may be http or https and are matched with and without a trailing slash, including `AUTH0_ADDITIONAL_ISSUERS`. Remote JWKS responses are cached
for `AUTH0_JWKS_CACHE_TTL_SECONDS` (default 300 seconds), refreshed when an
unknown key ID is encountered, and bounded by `AUTH0_JWKS_REQUEST_TIMEOUT_SECONDS`
(default 5 seconds). Inline JWKS is for tests only.

GitHub Actions OIDC tokens are verified by `POST /v1/github-actions/verify`. The issuer
(`GITHUB_OIDC_ISSUER`, default `https://token.actions.githubusercontent.com`) and audience
(`GITHUB_OIDC_AUDIENCE`, default `https://registry.fideslayer.com`) are optional. `GITHUB_OIDC_ENABLED=false` turns the endpoint off and needs no GitHub JWKS at startup. A value
that is set but blank fails startup. `GITHUB_OIDC_JWKS_URL` defaults to `{GITHUB_OIDC_ISSUER}/.well-known/jwks`.
It shares the JWKS cache TTL and request timeout above.

## Product integration

The FidesLayer product API reaches this service through a private `AUTH_SERVICE_BASE_URL`
and shares the internal `AUTH_SERVICE_API_KEY`. The browser integration remains in
FidesLayer: it owns Auth0 Universal Login, the PKCE callback, token cache, and bearer-token
attachment. Passwordless Email remains the configured passwordless login experience.

## Repository layout

- `src/` — executable service code organized by responsibility; see [ARCHITECTURE.md](ARCHITECTURE.md).
- `infra/` — Auth0/OpenTofu and deployment-facing infrastructure contracts.
- `Dockerfile` — container runtime entrypoint; the canonical local Compose stack is maintained in the infrastructure repository at `deploy/compose/compose.yaml`.
- `.github/` — image build and release workflows.

For local setup, tests, Compose, container validation, Auth0 integration details, and
deployment conventions, see [CONTRIBUTING.md](CONTRIBUTING.md).

## License

The Auth Service is source-available under the [Functional Source License, Version 1.1, ALv2 Future License](LICENSE.md) (FSL-1.1-ALv2). You may use it for any purpose except a competing use. Each version becomes available under the Apache License, Version 2.0, two years after its release.
