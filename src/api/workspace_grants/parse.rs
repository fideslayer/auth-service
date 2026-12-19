use super::models::GrantRequest;
use crate::{
    authorization::{
        grant_rules::PermissionsMode,
        grants::{
            Grant, GrantAction, GrantResource, SystemScope, ALL_ACTIONS, ALL_ENVIRONMENTS,
            ALL_RESOURCES,
        },
        stored_grant::{action_name, environment_name, resource_name, PrincipalKind},
    },
    error::ServiceError,
};

fn bad(message: &str) -> ServiceError {
    ServiceError::BadRequest(message.into())
}

/// A principal id is a token subject: non-empty, at most 256 characters, no control characters.
pub(crate) fn principal_id(value: &str) -> Result<String, ServiceError> {
    let value = value.trim();
    if value.is_empty() || value.len() > 256 || value.chars().any(char::is_control) {
        return Err(bad(
            "principal id must be 1 to 256 characters without control characters",
        ));
    }
    Ok(value.to_owned())
}

pub(crate) fn mode(value: &str) -> Result<PermissionsMode, ServiceError> {
    match value {
        "default" => Ok(PermissionsMode::DefaultFull),
        "custom" => Ok(PermissionsMode::Custom),
        _ => Err(bad("mode must be default or custom")),
    }
}

pub(crate) fn mode_name(mode: PermissionsMode) -> &'static str {
    match mode {
        PermissionsMode::DefaultFull => "default",
        PermissionsMode::Custom => "custom",
    }
}

impl GrantRequest {
    pub(crate) fn kind(&self) -> Result<PrincipalKind, ServiceError> {
        PrincipalKind::parse(&self.principal_kind)
            .ok_or_else(|| bad("principal_kind must be person, agent or key"))
    }

    /// Checks every field the way the database constraints do, so a bad row is a 400.
    pub(crate) fn grant(&self) -> Result<Grant, ServiceError> {
        let action = ALL_ACTIONS
            .into_iter()
            .find(|&a| action_name(a) == self.action)
            .ok_or_else(|| bad("action must be view, create, edit, delete or approve"))?;
        let resource = ALL_RESOURCES
            .into_iter()
            .find(|&r| resource_name(r) == self.resource_type)
            .ok_or_else(|| bad("resource_type must be runs, flows, systems, reports or access"))?;
        if action == GrantAction::Approve && resource != GrantResource::Runs {
            return Err(bad("approve is only valid on runs"));
        }
        let systems = match &self.systems {
            None => SystemScope::All,
            Some(ids) if ids.is_empty() || ids.iter().any(|id| id.trim().is_empty()) => {
                return Err(bad("systems must be absent or a list of System ids"));
            }
            Some(ids) => SystemScope::Only(ids.clone()),
        };
        let environments: Vec<_> = self
            .environments
            .iter()
            .map(|name| {
                ALL_ENVIRONMENTS
                    .into_iter()
                    .find(|&e| environment_name(e) == name)
                    .ok_or_else(|| bad("environments must be some of production, staging, preview"))
            })
            .collect::<Result<_, _>>()?;
        if environments.is_empty() {
            return Err(bad("environments must not be empty"));
        }
        Ok(Grant {
            action,
            resource,
            systems,
            environments,
        })
    }
}
