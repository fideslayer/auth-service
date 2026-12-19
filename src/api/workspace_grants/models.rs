use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

use super::parse::mode_name;
use crate::authorization::{
    grants::SystemScope,
    stored_grant::{action_name, environment_name, resource_name, AgentMode, StoredGrant},
};

/// One grant row to write. `systems` absent or null covers every System.
#[derive(Debug, Deserialize, ToSchema)]
pub(crate) struct GrantRequest {
    /// `person` (a member), `agent` (an agent in `custom` mode) or `key`.
    pub(crate) principal_kind: String,
    /// The user id of the member, the agent id, or the key id: the token subject.
    pub(crate) principal_id: String,
    /// `view`, `create`, `edit`, `delete` or `approve` (`approve` only on `runs`).
    pub(crate) action: String,
    /// `runs`, `flows`, `systems`, `reports` or `access`.
    pub(crate) resource_type: String,
    pub(crate) systems: Option<Vec<String>>,
    /// Some of `production`, `staging` and `preview`.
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

#[derive(Debug, Deserialize, ToSchema)]
pub(crate) struct AgentModeRequest {
    pub(crate) person_user_id: String,
    /// `default` follows the person. `custom` uses the rows of the agent.
    pub(crate) mode: String,
}

#[derive(Debug, Serialize, ToSchema)]
pub(crate) struct AgentModeResponse {
    pub(crate) agent_principal_id: String,
    pub(crate) person_user_id: String,
    pub(crate) mode: String,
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

impl From<AgentMode> for AgentModeResponse {
    fn from(agent: AgentMode) -> Self {
        Self {
            agent_principal_id: agent.agent_principal_id,
            person_user_id: agent.person_user_id,
            mode: mode_name(agent.mode).into(),
        }
    }
}
