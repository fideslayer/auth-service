use crate::authorization::{
    grant_rules::{AgentAccess, PermissionsMode},
    stored_grant::{AgentMode, PrincipalKind},
};
use crate::error::ServiceError;
use crate::workspaces::InMemoryWorkspaceRepository;

impl InMemoryWorkspaceRepository {
    pub(super) fn list_agent_modes_inner(&self, workspace: &str) -> Vec<AgentMode> {
        let state = self.state.read().unwrap();
        let mut modes: Vec<AgentMode> = state
            .agent_access
            .iter()
            .filter(|((w, _), _)| w == workspace)
            .map(|((_, agent), access)| AgentMode {
                agent_principal_id: agent.clone(),
                person_user_id: access.person_user_id.clone(),
                mode: access.mode,
            })
            .collect();
        modes.sort_by(|a, b| a.agent_principal_id.cmp(&b.agent_principal_id));
        modes
    }

    /// The person must be a member, and the agent id must not be a member: a
    /// subject that is a member decides as that person. Moving to `default`
    /// drops the agent's rows, so they never come back by accident.
    pub(super) fn put_agent_mode_inner(
        &self,
        workspace: &str,
        mode: AgentMode,
    ) -> Result<(), ServiceError> {
        let mut state = self.state.write().unwrap();
        let person = (workspace.to_string(), mode.person_user_id.clone());
        let agent = (workspace.to_string(), mode.agent_principal_id.clone());
        if !state.memberships.contains_key(&person) {
            return Err(ServiceError::NotFound);
        }
        if state.memberships.contains_key(&agent) {
            return Err(ServiceError::Conflict(
                "the agent id is a member of the workspace".into(),
            ));
        }
        if mode.mode == PermissionsMode::DefaultFull {
            Self::drop_agent_rows(&mut state, workspace, &mode.agent_principal_id);
        }
        state.agent_access.insert(
            agent,
            AgentAccess {
                person_user_id: mode.person_user_id,
                mode: mode.mode,
            },
        );
        Ok(())
    }

    pub(super) fn delete_agent_mode_inner(&self, workspace: &str, agent: &str) -> bool {
        let mut state = self.state.write().unwrap();
        let removed = state
            .agent_access
            .remove(&(workspace.to_string(), agent.to_string()))
            .is_some();
        Self::drop_agent_rows(&mut state, workspace, agent);
        removed
    }

    /// Like the Postgres cascade: a removed member's rows, agents and agent rows go too.
    pub(in crate::workspaces) fn drop_member_rows(
        state: &mut crate::workspaces::in_memory::InMemoryWorkspaceState,
        workspace: &str,
        user: &str,
    ) {
        let agents: Vec<String> = state
            .agent_access
            .iter()
            .filter(|((w, _), access)| w == workspace && access.person_user_id == user)
            .map(|((_, agent), _)| agent.clone())
            .collect();
        for agent in &agents {
            Self::drop_agent_rows(state, workspace, agent);
            state
                .agent_access
                .remove(&(workspace.into(), agent.clone()));
        }
        state.member_access.remove(&(workspace.into(), user.into()));
        state.written_grants.retain(|(w, stored)| {
            !(w == workspace && stored.kind == PrincipalKind::Person && stored.principal_id == user)
        });
    }

    pub(in crate::workspaces) fn drop_agent_rows(
        state: &mut crate::workspaces::in_memory::InMemoryWorkspaceState,
        workspace: &str,
        agent: &str,
    ) {
        state.written_grants.retain(|(w, stored)| {
            !(w == workspace && stored.kind == PrincipalKind::Agent && stored.principal_id == agent)
        });
        state
            .principal_grants
            .remove(&(workspace.to_string(), "agent", agent.to_string()));
    }
}
