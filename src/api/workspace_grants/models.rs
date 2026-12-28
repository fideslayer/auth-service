use super::agent_models::AgentModeResponse;
use super::schema_enums::{ActionName, PrincipalKindName, ResourceTypeName};
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

use crate::{
    authorization::{
        grants::{
            Grant, GrantAction, GrantResource, SystemScope, ALL_ACTIONS, ALL_ENVIRONMENTS,
            ALL_RESOURCES,
        },
        resource::Environment,
        stored_grant::{action_name, environment_name, resource_name, PrincipalKind, StoredGrant},
    },
    error::ServiceError,
};

/// One grant row to write. `systems` absent or null covers every System.
#[derive(Debug, Deserialize, ToSchema)]
pub(crate) struct GrantRequest {
    /// `person` (a member), `agent` (an agent in `custom` mode) or `key`.
    #[schema(value_type = PrincipalKindName)]
    pub(crate) principal_kind: String,
    /// The user id of the member, the agent id, or the key id: the token subject.
    pub(crate) principal_id: String,
    /// `view`, `create`, `edit`, `delete` or `approve` (`approve` only on `runs`).
    #[schema(value_type = ActionName)]
    pub(crate) action: String,
    /// `runs`, `flows`, `systems`, `reports` or `access`.
    #[schema(value_type = ResourceTypeName)]
    pub(crate) resource_type: String,
    pub(crate) systems: Option<Vec<String>>,
    /// Some of `production`, `staging` and `preview`.
    #[schema(value_type = Vec<Environment>)]
    pub(crate) environments: Vec<String>,
}

#[derive(Debug, Serialize, ToSchema)]
pub(crate) struct GrantResponse {
    pub(crate) id: String,
    pub(crate) principal_kind: String,
    pub(crate) principal_id: String,
    pub(crate) action: String,
    pub(crate) resource_type: String,
    pub(crate) systems: Option<Vec<String>>,
    pub(crate) environments: Vec<String>,
}

#[derive(Debug, Serialize, ToSchema)]
pub(crate) struct GrantListResponse {
    pub(crate) grants: Vec<GrantResponse>,
    pub(crate) agents: Vec<AgentModeResponse>,
}

impl From<StoredGrant> for GrantResponse {
    fn from(stored: StoredGrant) -> Self {
        let grant = stored.grant;
        Self {
            id: stored.id,
            principal_kind: stored.kind.as_str().into(),
            principal_id: stored.principal_id,
            action: action_name(grant.action).into(),
            resource_type: resource_name(grant.resource).into(),
            systems: match grant.systems {
                SystemScope::All => None,
                SystemScope::Only(ids) => Some(ids),
            },
            environments: grant
                .environments
                .into_iter()
                .map(|e| environment_name(e).into())
                .collect(),
        }
    }
}

fn bad(message: &str) -> ServiceError {
    ServiceError::BadRequest(message.into())
}

/// A principal id is a token subject: non-empty, at most 256 characters, no control characters.
pub(crate) fn principal_id(value: &str) -> Result<String, ServiceError> {
    let value = value.trim();
    if value.is_empty() || value.chars().count() > 256 || value.chars().any(char::is_control) {
        return Err(bad(
            "principal id must be 1 to 256 characters without control characters",
        ));
    }
    Ok(value.to_owned())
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
            Some(ids) => {
                // Trim, then keep the first of each id: " a" and "a" store once.
                let mut seen = std::collections::HashSet::new();
                let ids = ids.iter().map(|id| id.trim()).filter(|id| seen.insert(*id));
                SystemScope::Only(ids.map(str::to_owned).collect())
            }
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
        if (1..environments.len()).any(|i| environments[..i].contains(&environments[i])) {
            return Err(bad("environments must not repeat"));
        }
        Ok(Grant {
            action,
            resource,
            systems,
            environments,
        })
    }
}
