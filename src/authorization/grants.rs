use crate::authorization::{resource::Environment, workspace_action::WorkspaceAction};

/// A kind of workspace resource a grant covers.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum GrantResource {
    Runs,
    Flows,
    Systems,
    Reports,
    Access,
}

impl GrantResource {
    /// Parses a request resource_type, singular or plural. Unknown names give None.
    pub(crate) fn from_resource_type(value: &str) -> Option<Self> {
        match value {
            "run" | "runs" => Some(Self::Runs),
            "flow" | "flows" => Some(Self::Flows),
            "system" | "systems" => Some(Self::Systems),
            "report" | "reports" => Some(Self::Reports),
            "access" => Some(Self::Access),
            _ => None,
        }
    }
}

/// An action on a resource. `Approve` is valid for runs only.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum GrantAction {
    View,
    Create,
    Edit,
    Delete,
    Approve,
}

pub(crate) const ALL_RESOURCES: [GrantResource; 5] = [
    GrantResource::Runs,
    GrantResource::Flows,
    GrantResource::Systems,
    GrantResource::Reports,
    GrantResource::Access,
];

pub(crate) const ALL_ACTIONS: [GrantAction; 5] = [
    GrantAction::View,
    GrantAction::Create,
    GrantAction::Edit,
    GrantAction::Delete,
    GrantAction::Approve,
];

pub(crate) const ALL_ENVIRONMENTS: [Environment; 3] = [
    Environment::Staging,
    Environment::Preview,
    Environment::Production,
];

/// Which Systems a grant covers: every System, or the listed ones.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum SystemScope {
    All,
    Only(Vec<String>),
}

impl SystemScope {
    fn includes(&self, system_id: Option<&str>) -> bool {
        match self {
            Self::All => true,
            Self::Only(ids) => system_id.is_some_and(|system| ids.iter().any(|id| id == system)),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Grant {
    pub(crate) action: GrantAction,
    pub(crate) resource: GrantResource,
    pub(crate) systems: SystemScope,
    pub(crate) environments: Vec<Environment>,
}

/// One check: may a principal do `action` on `resource` in this System and
/// environment.
pub(crate) struct GrantQuery<'a> {
    pub(crate) action: GrantAction,
    pub(crate) resource: GrantResource,
    pub(crate) system_id: Option<&'a str>,
    pub(crate) environment: Option<Environment>,
}

fn covers(grant: &Grant, query: &GrantQuery<'_>) -> bool {
    grant.action == query.action
        && grant.resource == query.resource
        && grant.systems.includes(query.system_id)
        && query
            .environment
            .is_some_and(|env| grant.environments.contains(&env))
        && approve_only_on_runs(query)
}

pub(crate) fn approve_only_on_runs(query: &GrantQuery<'_>) -> bool {
    query.action != GrantAction::Approve || query.resource == GrantResource::Runs
}

/// True when one of the grants covers the query.
pub(crate) fn allows(grants: &[Grant], query: &GrantQuery<'_>) -> bool {
    grants.iter().any(|grant| covers(grant, query))
}

/// The grant actions that a legacy workspace action covers. Every listed action
/// must be allowed (all, not any). Run starts a run, which creates one.
/// ManageAccess maps to create, edit and delete on the `Access` resource, so
/// callers pass that resource with it.
pub(crate) fn legacy_actions(action: WorkspaceAction) -> &'static [GrantAction] {
    match action {
        WorkspaceAction::View | WorkspaceAction::Read => &[GrantAction::View],
        WorkspaceAction::Edit | WorkspaceAction::Write => &[GrantAction::Edit, GrantAction::Create],
        WorkspaceAction::Run => &[GrantAction::Create],
        WorkspaceAction::ManageAccess => {
            &[GrantAction::Create, GrantAction::Edit, GrantAction::Delete]
        }
        WorkspaceAction::Delete => &[GrantAction::Delete],
    }
}

#[cfg(test)]
#[path = "grants_tests.rs"]
mod tests;

#[cfg(test)]
#[path = "grant_scope_tests.rs"]
mod scope_tests;

#[cfg(test)]
#[path = "grant_examples_tests.rs"]
mod examples_tests;
