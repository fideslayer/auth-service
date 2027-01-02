mod account;
#[cfg(test)]
mod agent_key_access_api_tests;
#[cfg(test)]
mod agent_key_api_fixtures;
mod authorize;
mod github_actions;
mod health;
mod json_body;
#[cfg(test)]
mod mcp_agent_key_tests;
#[cfg(test)]
mod mcp_capability_tests;
#[cfg(test)]
mod mcp_narrow_capability_tests;
pub(crate) mod openapi;
pub(crate) mod registry_token;
mod routes;
mod server;
mod state;
mod user_capabilities;
mod verify_capabilities;
#[path = "verify.controller.rs"]
mod verify_controller;
#[path = "verify.service.rs"]
mod verify_service;
mod web_cors;
#[cfg(test)]
mod workspace_access_api_tests;
#[cfg(test)]
mod workspace_existence_tests;
mod workspace_grants;
#[cfg(test)]
mod workspace_invitations;
#[cfg(test)]
#[path = "workspace_registry_url/rejects.rs"]
mod workspace_registry_url_rejects;
#[cfg(test)]
#[path = "workspace_registry_url/tests.rs"]
mod workspace_registry_url_tests;
mod workspace_roles;
#[cfg(test)]
mod workspace_service_action_tests;
mod workspaces;
pub(crate) use routes::router;
pub(crate) use server::serve;

#[cfg(test)]
#[path = "account_idp_deletion_tests.rs"]
mod account_idp_deletion_tests;
#[cfg(test)]
#[path = "account_status_tests.rs"]
mod account_status_tests;
#[cfg(test)]
#[path = "authorize_credential_type_tests.rs"]
mod authorize_credential_type_tests;
#[cfg(test)]
#[path = "authorize_tests.rs"]
mod authorize_tests;
#[cfg(test)]
mod browser_access_tests;
#[cfg(test)]
#[path = "browser_create_workspace_tests.rs"]
mod browser_create_workspace_tests;
#[cfg(test)]
#[path = "fallback_tests.rs"]
mod fallback_tests;
#[cfg(test)]
#[path = "github_actions_tests.rs"]
mod github_actions_tests;
#[cfg(test)]
#[path = "health_tests.rs"]
mod health_tests;
#[cfg(test)]
#[path = "json_body_order_tests.rs"]
mod json_body_order_tests;
#[cfg(test)]
#[path = "mcp_revoked_machine_tests.rs"]
mod mcp_revoked_machine_tests;
#[cfg(test)]
#[path = "openapi_tests.rs"]
mod openapi_tests;
#[cfg(test)]
#[path = "support_tests.rs"]
mod support_tests;
#[cfg(test)]
#[path = "tokens_tests.rs"]
mod tokens_tests;
#[cfg(test)]
#[path = "user_capabilities_tests.rs"]
mod user_capabilities_tests;
#[cfg(test)]
#[path = "verify_credential_type_tests.rs"]
mod verify_credential_type_tests;
#[cfg(test)]
#[path = "verify_error_body_tests.rs"]
mod verify_error_body_tests;
#[cfg(test)]
#[path = "verify_tests.rs"]
mod verify_tests;
#[cfg(test)]
#[path = "verify_workspace_roles_tests.rs"]
mod verify_workspace_roles_tests;
#[cfg(test)]
#[path = "workspace_roles_removed_admin_tests.rs"]
mod workspace_roles_removed_admin_tests;
#[cfg(test)]
#[path = "workspace_roles_tests.rs"]
mod workspace_roles_tests;

#[cfg(test)]
mod account_local_delete_tests;
#[cfg(test)]
mod account_registry_fixtures;
#[cfg(test)]
pub(crate) use account_registry_fixtures::LogBuffer;
#[cfg(test)]
mod account_registry_tests;
