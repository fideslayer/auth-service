use super::workspace_action::WorkspaceAction;
use crate::authorization::{
    grant_rules::{person_allows, MemberAccess},
    grants::{Grant, GrantAction, GrantQuery, GrantResource, SystemScope, ALL_ENVIRONMENTS},
};

/// The content resource types. Access is managed through `ManageAccess` only.
const CONTENT_TYPES: [GrantResource; 4] = [
    GrantResource::Runs,
    GrantResource::Flows,
    GrantResource::Systems,
    GrantResource::Reports,
];

/// A grant that holds on every System and every environment.
fn covers_everything(grant: &Grant) -> bool {
    grant.systems == SystemScope::All
        && ALL_ENVIRONMENTS
            .iter()
            .all(|environment| grant.environments.contains(environment))
}

/// Decides a legacy action without a resource. Only rows that cover every System
/// and every environment count for content actions. `ManageAccess` needs rows on
/// every System, and ignores environments, because Access is environment-free.
pub(super) fn resource_free_allowed(
    access: &MemberAccess,
    sole_member: bool,
    action: WorkspaceAction,
    mapped: &[GrantAction],
) -> bool {
    if action == WorkspaceAction::ManageAccess {
        let all_systems: Vec<Grant> = access
            .grants
            .iter()
            .filter(|grant| grant.systems == SystemScope::All)
            .cloned()
            .collect();
        return mapped.iter().all(|&grant_action| {
            person_allows(
                access.mode,
                &all_systems,
                sole_member,
                &GrantQuery {
                    action: grant_action,
                    resource: GrantResource::Access,
                    system_id: None,
                    environment: None,
                },
            )
        });
    }
    let wide: Vec<Grant> = access
        .grants
        .iter()
        .filter(|grant| covers_everything(grant))
        .cloned()
        .collect();
    // Each mapped content action must hold on every content type. Edit and Create
    // on different types never satisfy Write.
    mapped.iter().all(|&grant_action| {
        CONTENT_TYPES.iter().all(|&resource_type| {
            wide.iter()
                .any(|grant| grant.action == grant_action && grant.resource == resource_type)
        })
    })
}
