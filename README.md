# FidesLayer Auth Service

Standalone identity verification service for FidesLayer.

## Boundary

This repository owns:

- Auth0 issuer, audience, JWKS, algorithm, and registered-claim validation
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

### User Custom Agent capabilities

`GET` and `PUT` `/v1/me/custom-agent/capabilities` are self-service bearer-token endpoints for the signed-in user's requested Custom Agent profile. They deliberately do **not** accept a user ID, role, workspace, scope, or arbitrary attribute claim. The complete request body is limited to the allowlisted capabilities `read` and `write`:

```json
{"requested_capabilities":["read","write"]}
```

The profile is persisted per verified JWT subject. Unsupported values are rejected by schema validation and duplicate values are rejected with `400`. A request never grants authority: it only records user intent. For Registry/Gateway callers, trusted `POST /v1/verify` returns `effective_custom_agent_capabilities`, the intersection of requested capabilities and verified bearer scopes (`fideslayer:read` / `fideslayer:write`). It never projects an unrequested capability or an unverified scope.

### Workspaces

All workspace routes are private service-to-service endpoints: callers must send both
`Authorization: Bearer <access token>` and `X-Auth-Service-Key`. Workspace identity and
membership are stored in Postgres; the service runs the versioned migrations in
`migrations/` on startup and requires `AUTH_SERVICE_DATABASE_URL`.

- `GET` / `POST` `/v1/workspaces` list the authenticated user's persisted workspaces or create one. Creation makes the authenticated creator an `owner`.
- `GET` / `PATCH` `/v1/workspaces/{workspace_id}` reads an accessible workspace or updates it as an owner.
- `POST /v1/workspaces/{workspace_id}/archive` archives an owner-managed workspace; it is never destructively deleted.
- `GET` / `POST` `/v1/workspaces/{workspace_id}/memberships` lists memberships for a member or adds one as an owner.
- `PATCH` / `DELETE` `/v1/workspaces/{workspace_id}/memberships/{user_id}` updates or removes a membership as an owner. The service rejects removal or demotion of the last owner.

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

### Workspace environment prompt library

Registry authorizes the reusable Environment prompt map through `POST /v1/authorize`; it does not authorize individual environment keys, Systems, or environment-local policies. The literal product value remains `environment_key -> prompt`. For the one library owned by a workspace, Registry sends `resource_type: "environment_prompt_library"`, `resource_id` equal to `workspace_id`, and either `action: "read"` or `action: "write"`:

```json
{
  "action": "write",
  "resource": {
    "resource_type": "environment_prompt_library",
    "resource_id": "workspace_1",
    "workspace_id": "workspace_1"
  }
}
```

Auth Service resolves those actions through the workspace's OpenFGA `view` and `edit` relationships using a contextual workspace tuple. No authorization tuple is created for an individual environment key, and `classification` and `environment` attributes do not apply to this resource.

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
- `Dockerfile` — container runtime entrypoint; the canonical local Compose stack is maintained in the infrastructure repository at `deploy/compose/compose.yaml`.
- `.github/` — CI and release workflows.

For local setup, tests, Compose, container validation, Auth0 integration details, and
deployment conventions, see [CONTRIBUTING.md](CONTRIBUTING.md).
