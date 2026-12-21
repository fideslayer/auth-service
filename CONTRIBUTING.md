# Contributing to FidesLayer Auth Service

This document covers local development, validation, container work, and deployment-facing conventions. For the service's product boundary and verification API, see [README.md](README.md).

## Prerequisites

- Rust stable toolchain with `rustfmt` and `clippy` components
- Cargo
- Docker and Docker Compose, when testing the containerized service

The crate uses Rust 2021 and keeps its dependency lockfile committed. Use locked Cargo commands for reproducible validation.

## Local setup

Create a local environment file from the committed example:

```sh
cp .env.example .env
```

Set `AUTH_SERVICE_API_KEY`, `AUTH_SERVICE_DATABASE_URL`, `AUTH0_ISSUER`, one of
`AUTH0_AUDIENCE` or `AUTH0_AUDIENCES`, and `AUTH0_JWKS_URL` before starting the
service. The complete runtime contract is defined in `.env.example`:

- `AUTH_SERVICE_BIND_ADDR`
- `AUTH_SERVICE_API_KEY`
- `AUTH_SERVICE_DATABASE_URL` (required Postgres URL; migrations run at startup)
- `AUTH0_ISSUER`
- `AUTH0_AUDIENCE`
- `AUTH0_JWKS_URL`
- `AUTH0_JWT_ALGORITHM`
- `AUTH0_JWKS_CACHE_TTL_SECONDS`
- `AUTH0_JWKS_REQUEST_TIMEOUT_SECONDS`
- `AUTH0_MANAGEMENT_CLIENT_ID` (required only when `IDP_USER_DELETION=auth0`)
- `AUTH0_MANAGEMENT_CLIENT_SECRET` (required only when `IDP_USER_DELETION=auth0`)
- `AUTH0_MANAGEMENT_AUDIENCE` (optional)
- `IDP_USER_DELETION` (optional; `auth0` default, or `none` to keep the IdP user on `DELETE /v1/account`)
- `AUTH0_WEB_CLIENT_ID` (optional; unset or blank means web session tokens get no `credential_type`)
- `RESEND_API_KEY` (optional; unset skips invitation emails)
- `INVITE_EMAIL_FROM` (optional)
- `WEB_APP_URL` (optional; linked from invitation emails)
- `RESEND_API_URL` (optional; points tests at a mock server)
- `SMTP_HOST`, `SMTP_PORT`, `SMTP_TLS`, `SMTP_USER`, `SMTP_PASSWORD`, `SMTP_FROM` (optional; SMTP invitation email when `RESEND_API_KEY` is unset)

An OIDC provider other than Auth0 must issue access tokens that the service accepts. Verification is generic RS256 with `iss`, `aud`, `exp` and `sub` required. The service reads these claims from the token:

- `sub` (required), `email`, `email_verified` (optional, default `false`)
- `scope` (optional; space-separated)
- `azp`, `gty` (optional; used to tell session tokens from API tokens)
- `https://fideslayer.com/workspace_ids`, `https://fideslayer.com/workspace_roles`, `https://fideslayer.com/department`, `https://fideslayer.com/plan`, `https://fideslayer.com/clearance`, `https://fideslayer.com/account_status`, `https://fideslayer.com/mfa_verified`, `https://fideslayer.com/name`, `https://fideslayer.com/client_name` (all optional)

`AUTH0_JWKS_JSON` is a test-only inline-JWKS override. Never use it in production. Keep `.env`, provider credentials, client secrets, and production service keys untracked.

## Development commands

Run the service locally:

```sh
cargo run --locked --bin fideslayer-auth-service
```

The default local address is `http://127.0.0.1:8788` when `AUTH_SERVICE_BIND_ADDR` is set accordingly.

Run the required checks individually:

```sh
cargo fmt --all -- --check
linecheck .
cargo nextest run --locked
cargo clippy --all-targets --all-features -- -D warnings
RUSTDOCFLAGS="-D warnings" cargo doc --no-deps --document-private-items
```

The test suite uses the inline JWKS override where needed, so tests do not require live Auth0 credentials.

## CI validation

The `checks` GitHub Actions workflow runs formatting, locked `cargo nextest` tests, Clippy, the client crate checks, `cargo deny check advisories`, and documentation, all with warnings denied. The `changesets` workflow requires a `.changeset/*.md` file when source files change relative to `develop`, and the `linecheck` workflow enforces the source-length limits. On a `develop` push, the `staging-image` workflow calls `checks` first and builds the staging image only when it passes. Run the same commands locally before you push. Install the test runner with `cargo install --locked cargo-nextest` if needed. Run `npm install` once to get the changesets CLI.

## Container validation

The sole local Compose stack is maintained in the infrastructure repository at `deploy/compose/compose.yaml`. From that repository, use its `./dev setup`, `./dev doctor`, and `./dev up` workflow to run Auth Service with the rest of FidesLayer.

To validate this service's image build directly:

```sh
docker build --tag fideslayer-auth-service:local .
```

## API smoke checks

`GET /health` is public. The verification endpoint is an internal service-to-service API and requires both headers:

```sh
curl http://127.0.0.1:8788/health
curl --request POST http://127.0.0.1:8788/v1/verify \
  --header 'Authorization: Bearer <Auth0 access token>' \
  --header 'X-Auth-Service-Key: <internal service key>'
```

Use a real access token only in a controlled local environment. Do not put tokens or service keys in committed files, shell history shared with others, logs, or issue comments.

## Auth0 and integration boundaries

Local development uses the dev Auth0 tenant `fideslayer-dev.us.auth0.com` and
the dev Registry API audience `https://registry.dev.fideslayer.com`, as in
`.env.example`. Never point a local environment at the production tenant.
Production uses the production tenant and audience `https://registry.fideslayer.com`.
In each environment, the audience must match `AUTH0_AUDIENCE` and the browser
`VITE_AUTH0_AUDIENCE`; it is an OAuth audience, not a public Auth Service or
Registry network address. Production validation uses `RS256` and remote JWKS.

Passwordless Email is configured in the Auth0 tenant/application, not through committed repository secrets. The browser application owns Universal Login, the PKCE callback, token caching, and bearer-token attachment. This Auth Service owns or invokes the ABAC Policy Engine; the FidesLayer product API supplies trusted resource/context attributes and enforces the returned decision.

For Auth0 infrastructure work, see [infra/README.md](infra/README.md) and [infra/auth0/README.md](infra/auth0/README.md). Existing tenant resources must be inventoried and imported before they are managed with OpenTofu.

## Deployment expectations

- Run the service on a private network reachable by the FidesLayer product API.
- Do not expose `/v1/verify` directly to browsers or the public internet.
- Inject `AUTH_SERVICE_API_KEY` into both the product API and auth service through the deployment secret manager.
- Use a long random service key and coordinate key rotation across both services.
- Keep production Auth0 validation on `RS256` with remote JWKS.

The staging image workflow builds and pushes the container on every merge to `develop`. Version tags publish the container image to `ghcr.io/fideslayer/auth-service`.

The production image workflow runs on every push to `main`. It copies the staging-proven image for the matching `develop` commit into the production registry by digest, without rebuilding it.

## Change guidelines

Keep authentication and product authorization separate. Changes in this repository should remain focused on issuer/audience/JWKS/token validation, trusted-principal projection, and the internal verification boundary. Add or update tests for validation behavior and run the full check set before opening a pull request.
