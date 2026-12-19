use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

use crate::{
    authorization::{grant_rules::PermissionsMode, stored_grant::AgentMode},
    error::ServiceError,
};

#[derive(Debug, Deserialize, ToSchema)]
pub(crate) struct AgentModeRequest {
    /// The member the agent acts for. An agent never exceeds its person.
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

pub(crate) fn mode(value: &str) -> Result<PermissionsMode, ServiceError> {
    match value {
        "default" => Ok(PermissionsMode::DefaultFull),
        "custom" => Ok(PermissionsMode::Custom),
        _ => Err(ServiceError::BadRequest(
            "mode must be default or custom".into(),
        )),
    }
}

fn mode_name(mode: PermissionsMode) -> &'static str {
    match mode {
        PermissionsMode::DefaultFull => "default",
        PermissionsMode::Custom => "custom",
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
