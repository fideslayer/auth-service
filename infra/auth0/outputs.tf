output "api_identifier" {
  description = "Audience to configure as AUTH0_AUDIENCE and VITE_AUTH0_AUDIENCE."
  value       = auth0_resource_server.fideslayer_api.identifier
}

output "spa_client_id" {
  description = "Public SPA client ID for the browser application."
  value       = auth0_client.fideslayer_spa.client_id
}

output "passwordless_connection_name" {
  description = "Connection name for the browser login request."
  value       = var.manage_passwordless_email ? auth0_connection.passwordless_email[0].name : "email"
}
