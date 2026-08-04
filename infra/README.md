# Auth service infrastructure contract

This repository intentionally does not invent Auth0 tenant resources or state. The source FidesLayer repository contained no tracked Auth0 OpenTofu/Terraform module to move, and Auth0 tenant objects must be adopted from the real tenant before they are managed as IaC.

## Runtime boundary

- Run `fideslayer-auth-service` on a private network.
- Allow the FidesLayer product API to reach port `8788`.
- Do not expose `/v1/verify` directly to browsers or the public internet.
- Provide `AUTH_SERVICE_API_KEY` to both services through the deployment secret manager.
- Provide Auth0 issuer, audience, JWKS URL, and `RS256` algorithm to the auth service.

## Future Auth0 IaC adoption

The OpenTofu module lives in `infra/auth0/`. It is intentionally conservative: Passwordless Email management is opt-in, and existing tenant objects must be inventoried and imported before any apply. See `infra/auth0/README.md` for bootstrap, environment variables, and import commands.
