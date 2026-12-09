# Auth service infrastructure contract

This repository intentionally does not invent Auth0 tenant resources or state. The source FidesLayer repository contained no tracked Auth0 OpenTofu/Terraform module to move, and Auth0 tenant objects must be adopted from the real tenant before they are managed as IaC.

## Runtime boundary

- Run `fideslayer-auth-service` on a private network.
- Allow the FidesLayer product API to reach port `8788`.
- Do not expose `/v1/verify` directly to browsers or the public internet.
- Provide `AUTH_SERVICE_API_KEY` to both services through the deployment secret manager.
- Provide Auth0 issuer, the Registry audience of the environment, JWKS URL, and `RS256` algorithm to the Auth Service.

| Environment | Auth0 tenant | Registry audience |
| --- | --- | --- |
| Dev (local development) | `fideslayer-dev.us.auth0.com` | `https://registry.dev.fideslayer.com` |
| Staging | `fideslayer-staging.us.auth0.com` | `https://registry.fideslayer.com` |
| Production | production tenant | `https://registry.fideslayer.com` |

## Canonical Auth0 IaC

Each environment has its own Auth0 tenant. The canonical OpenTofu module that
configures each tenant lives in
[`fideslayer/infrastructure`](https://github.com/fideslayer/infrastructure/tree/main/infra/auth0).
It manages the Registry API resource server with the audience of each
environment, as in the table above. Inventory and import existing tenant objects
before any apply; see that module's README for bootstrap and migration steps.
