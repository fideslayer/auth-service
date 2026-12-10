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

The module does not enable Passwordless Email or the tenant email provider by default. Inventory the real tenant first, enable the relevant management flags, then import existing objects before planning changes:

```sh
tofu import 'auth0_resource_server.fideslayer_api' '<resource-server-id>'
tofu import 'auth0_client.fideslayer_spa' '<spa-client-id>'
tofu import 'auth0_client_grant.fideslayer_spa_api' '<client-grant-id>'
tofu import 'auth0_connection.passwordless_email[0]' '<passwordless-connection-id>'
tofu import 'auth0_connection_clients.passwordless_email[0]' '<passwordless-connection-id>'
tofu import 'auth0_email_provider.resend_smtp[0]' 'email'
```

Do not apply an empty or unimported configuration to a tenant that already contains these objects: it can propose duplicates or destructive drift. Review the plan and reconcile it with the tenant inventory first.

## Resend transactional email

Auth0 sends Passwordless Email through its tenant-level email provider, not through the Auth Service. This module can configure Resend's SMTP endpoint when `manage_email_provider = true`.

1. In Resend, add and verify `fideslayer.com` (or the sending subdomain) and publish the DNS records Resend supplies for DKIM and SPF.
2. Set the matching verified sender in `email_provider_from_address` (default: `auth@fideslayer.com`).
3. Store the Resend API key only in the secret manager as `TF_VAR_resend_smtp_api_key`; never add it to a `.tfvars` file or source control.
4. Import the existing Auth0 email provider before enabling its management, then review the plan. The provider credentials are sensitive and will be held in encrypted remote state.

After apply, send a fresh Passwordless Email and inspect the received headers. Require aligned `SPF=PASS`, `DKIM=PASS`, and `DMARC=PASS` before treating inbox placement as fixed.

## Runtime/browser environment mapping

After a successful plan/apply, configure the service with:

- `AUTH0_ISSUER=https://<AUTH0_DOMAIN>/`
- `AUTH0_AUDIENCE=<REGISTRY_AUDIENCE>`
- `AUTH0_JWKS_URL=https://<AUTH0_DOMAIN>/.well-known/jwks.json`
- `AUTH0_JWT_ALGORITHM=RS256`

Configure the browser application with the output `spa_client_id`,
`VITE_AUTH0_AUDIENCE=<REGISTRY_AUDIENCE>`, and
`VITE_AUTH0_EMAIL_CONNECTION=email` for Passwordless Email. The Registry
audience is the shared OAuth identifier for browser requests and Auth Service
validation; it does not make either service public.

| Environment | `AUTH0_DOMAIN` | `<REGISTRY_AUDIENCE>` |
| --- | --- | --- |
| Local development | `fideslayer-dev.us.auth0.com` | `https://registry.dev.fideslayer.com` |
| Staging | `fideslayer-staging.us.auth0.com` | `https://registry.fideslayer.com` |
| Production | production tenant | `https://registry.fideslayer.com` |

Local development never uses the production tenant.

OpenTofu state contains sensitive tenant configuration. Use encrypted remote state before shared or production use; local state is for bootstrap/reconciliation only.
