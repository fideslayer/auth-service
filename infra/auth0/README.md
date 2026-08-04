# Auth0 OpenTofu module

This module is the declarative boundary for the FidesLayer Auth0 tenant. It models the API/resource server, browser SPA, SPA-to-API grant, and (when explicitly enabled) Passwordless Email connection assignment.

## Bootstrap

```sh
cd infra/auth0
cp environments/local.tfvars.example environments/local.tfvars
# Export AUTH0_DOMAIN, AUTH0_CLIENT_ID, and AUTH0_CLIENT_SECRET from a secret manager.
tofu init
tofu fmt -check
tofu validate
tofu plan -var-file=environments/local.tfvars
```

The provider credentials must belong to a dedicated Auth0 Management API application with the minimum required scopes. Do not place credentials in `.tfvars`, state, or source files.

## Existing tenant adoption

The module does not enable Passwordless Email management by default. Inventory the real tenant first, set `manage_passwordless_email = true`, then import existing objects before planning changes:

```sh
tofu import 'auth0_resource_server.fideslayer_api' '<resource-server-id>'
tofu import 'auth0_client.fideslayer_spa' '<spa-client-id>'
tofu import 'auth0_client_grant.fideslayer_spa_api' '<client-grant-id>'
tofu import 'auth0_connection.passwordless_email[0]' '<passwordless-connection-id>'
tofu import 'auth0_connection_clients.passwordless_email[0]' '<passwordless-connection-id>'
```

Do not apply an empty or unimported configuration to a tenant that already contains these objects: it can propose duplicates or destructive drift. Review the plan and reconcile it with the tenant inventory first.

## Runtime/browser environment mapping

After a successful plan/apply, configure the service with:

- `AUTH0_ISSUER=https://<AUTH0_DOMAIN>/`
- `AUTH0_AUDIENCE=<output api_identifier>`
- `AUTH0_JWKS_URL=https://<AUTH0_DOMAIN>/.well-known/jwks.json`
- `AUTH0_JWT_ALGORITHM=RS256`

Configure the browser application with the output `spa_client_id`, the same API identifier as its audience, and `VITE_AUTH0_EMAIL_CONNECTION=email` for Passwordless Email.

OpenTofu state contains sensitive tenant configuration. Use encrypted remote state before shared or production use; local state is for bootstrap/reconciliation only.
