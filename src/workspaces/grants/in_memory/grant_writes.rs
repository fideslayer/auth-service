use crate::authorization::{
    grant_rules::{MemberAccess, PermissionsMode},
    stored_grant::{NewGrant, PrincipalKind, StoredGrant},
};
use crate::error::ServiceError;
use crate::workspaces::InMemoryWorkspaceRepository;

impl InMemoryWorkspaceRepository {
    pub(super) fn list_grants_inner(&self, workspace: &str) -> Vec<StoredGrant> {
        let state = self.state.read().unwrap();
        state
            .written_grants
            .iter()
            .filter(|(w, _)| w == workspace)
            .map(|(_, stored)| stored.clone())
            .collect()
    }

    /// Mirrors Postgres: a person grant makes the member `custom`. An agent grant
    /// needs the agent in `custom` mode. A duplicate row is a conflict.
    pub(super) fn add_grant_inner(
        &self,
        workspace: &str,
        new: NewGrant,
    ) -> Result<StoredGrant, ServiceError> {
        let mut state = self.state.write().unwrap();
        let key = (workspace.to_string(), new.principal_id.clone());
        match new.kind {
            PrincipalKind::Person => {
                if !state.memberships.contains_key(&key) {
                    return Err(ServiceError::NotFound);
                }
                let access = state.member_access.entry(key).or_insert(MemberAccess {
                    mode: PermissionsMode::DefaultFull,
                    grants: Vec::new(),
                });
                access.mode = PermissionsMode::Custom;
            }
            PrincipalKind::Agent => {
                let custom = state
                    .agent_access
                    .get(&key)
                    .is_some_and(|agent| agent.mode == PermissionsMode::Custom);
                if !custom {
                    return Err(ServiceError::Conflict(
                        "the agent is not in custom mode".into(),
                    ));
                }
            }
            PrincipalKind::Key => {}
        }
        let duplicate = state.written_grants.iter().any(|(w, stored)| {
            w == workspace
                && stored.kind == new.kind
                && stored.principal_id == new.principal_id
                && stored.grant == new.grant
        });
        if duplicate {
            return Err(ServiceError::Conflict("the grant already exists".into()));
        }
        let stored = StoredGrant {
            id: uuid::Uuid::new_v4().to_string(),
            kind: new.kind,
            principal_id: new.principal_id,
            grant: new.grant,
        };
        state
            .written_grants
            .push((workspace.to_string(), stored.clone()));
        Ok(stored)
    }

    /// Mirrors Postgres: the member's mode becomes `default_full` and its person rows go.
    pub(super) fn reset_member_access_inner(&self, workspace: &str, user: &str) -> bool {
        let mut state = self.state.write().unwrap();
        let key = (workspace.to_string(), user.to_string());
        if !state.memberships.contains_key(&key) {
            return false;
        }
        let access = state.member_access.entry(key).or_insert(MemberAccess {
            mode: PermissionsMode::DefaultFull,
            grants: Vec::new(),
        });
        access.mode = PermissionsMode::DefaultFull;
        access.grants.clear();
        state.written_grants.retain(|(w, stored)| {
            !(w == workspace && stored.kind == PrincipalKind::Person && stored.principal_id == user)
        });
        true
    }

    pub(super) fn delete_grant_inner(&self, workspace: &str, id: &str) -> bool {
        let mut state = self.state.write().unwrap();
        let before = state.written_grants.len();
        state
            .written_grants
            .retain(|(w, stored)| !(w == workspace && stored.id == id));
        state.written_grants.len() != before
    }
}

impl InMemoryWorkspaceRepository {
    /// Active workspaces where the principal has an agent mode row or key rows.
    pub(super) fn principal_workspaces_inner(&self, principal: &str) -> Vec<String> {
        let state = self.state.read().unwrap();
        let mut ids: Vec<String> = state
            .agent_access
            .keys()
            .filter(|(_, agent)| agent == principal)
            .map(|(workspace, _)| workspace.clone())
            .chain(
                state
                    .principal_grants
                    .iter()
                    .filter(|((_, kind, id), rows)| {
                        *kind == "key" && id == principal && !rows.is_empty()
                    })
                    .map(|((workspace, _, _), _)| workspace.clone()),
            )
            .chain(
                state
                    .written_grants
                    .iter()
                    .filter(|(_, g)| g.kind == PrincipalKind::Key && g.principal_id == principal)
                    .map(|(workspace, _)| workspace.clone()),
            )
            .filter(|id| {
                state
                    .workspaces
                    .get(id)
                    .is_some_and(|w| w.archived_at.is_none())
            })
            .collect();
        ids.sort();
        ids.dedup();
        ids
    }
}
