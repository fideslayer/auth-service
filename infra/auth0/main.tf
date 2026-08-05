resource "auth0_resource_server" "fideslayer_api" {
  name        = var.api_name
  identifier  = var.api_identifier
  signing_alg = "RS256"

  allow_offline_access                            = false
  allow_online_access                             = false
  skip_consent_for_verifiable_first_party_clients = true
}

resource "auth0_client" "fideslayer_spa" {
  name            = var.spa_name
  app_type        = "spa"
  is_first_party  = true
  oidc_conformant = true

  callbacks           = var.callbacks
  allowed_logout_urls = var.allowed_logout_urls
  allowed_origins     = var.allowed_origins
  web_origins         = var.web_origins

  grant_types = [
    "authorization_code",
    "implicit",
    "refresh_token",
  ]

  skip_non_verifiable_callback_uri_confirmation_prompt = true

  refresh_token {
    rotation_type   = "non-rotating"
    expiration_type = "non-expiring"
  }
}

resource "auth0_connection" "passwordless_email" {
  count = var.manage_passwordless_email ? 1 : 0

  name     = "email"
  strategy = "email"
}

resource "auth0_connection_clients" "passwordless_email" {
  count = var.manage_passwordless_email ? 1 : 0

  connection_id   = auth0_connection.passwordless_email[0].id
  enabled_clients = [auth0_client.fideslayer_spa.client_id]
}

resource "auth0_client_grant" "fideslayer_spa_api" {
  client_id = auth0_client.fideslayer_spa.client_id
  audience  = auth0_resource_server.fideslayer_api.identifier
  scopes    = ["openid", "profile", "email"]
}
