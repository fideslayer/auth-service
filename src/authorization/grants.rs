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
    /// Parses a request `resource_type`, singular or plural. Unknown names give None.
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

/// How one query is decided from a set of rows: the person, agent or key rule.
pub(crate) type Decide<'a> = &'a dyn Fn(&[Grant], &GrantQuery<'_>) -> bool;

/// One check: may a principal do `action` on `resource` in this System and
/// environment.
pub(crate) struct GrantQuery<'a> {
    pub(crate) action: GrantAction,
    pub(crate) resource: GrantResource,
    pub(crate) system_id: Option<&'a str>,
    pub(crate) environment: Option<Environment>,
}

/// One grant row covers the query. Approve on non-runs never reaches here: the
/// database CHECK and the preset builder never create such a row.
/// Access and reports have no environment, so a grant matches them by action and
/// resource only. Runs, flows and systems stay environment-bound and fail closed.
fn environment_free(resource: GrantResource) -> bool {
    matches!(resource, GrantResource::Access | GrantResource::Reports)
}

fn covers(grant: &Grant, query: &GrantQuery<'_>) -> bool {
    grant.action == query.action
        && grant.resource == query.resource
        && grant.systems.includes(query.system_id)
        && (environment_free(query.resource)
            || query
                .environment
                .is_some_and(|env| grant.environments.contains(&env)))
}

/// True when one of the grants covers the query.
pub(crate) fn allows(grants: &[Grant], query: &GrantQuery<'_>) -> bool {
    grants.iter().any(|grant| covers(grant, query))
}

/// The grant actions that a legacy workspace action covers. Every listed action
/// must be allowed on the request's resource type (all, not any): Edit and
/// Write need both Edit and Create there. Run starts a run, which creates one.
/// `ManageAccess` maps to create, edit and delete on the `Access` resource, so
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
        WorkspaceAction::Approve => &[GrantAction::Approve],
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
