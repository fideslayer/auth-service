use crate::authorization::grants::{
    Grant, GrantAction, GrantResource, SystemScope, ALL_ACTIONS, ALL_ENVIRONMENTS, ALL_RESOURCES,
};

/// Role presets that a membership expands to.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum WorkspacePreset {
    Owner,
    Manager,
    Viewer,
}

/// Expands a role preset to its grants over every System and environment.
pub(crate) fn preset_grants(preset: WorkspacePreset) -> Vec<Grant> {
    let grant = |action, resource| Grant {
        action,
        resource,
        systems: SystemScope::All,
        environments: ALL_ENVIRONMENTS.to_vec(),
    };
    match preset {
        WorkspacePreset::Owner => ALL_ACTIONS
            .iter()
            .flat_map(|&action| {
                ALL_RESOURCES
                    .iter()
                    .map(move |&resource| grant(action, resource))
            })
            .collect(),
        WorkspacePreset::Viewer => ALL_RESOURCES
            .iter()
            .map(|&resource| grant(GrantAction::View, resource))
            .collect(),
        WorkspacePreset::Manager => {
            let mut grants: Vec<Grant> = ALL_RESOURCES
                .iter()
                .map(|&resource| grant(GrantAction::View, resource))
                .collect();
            for resource in [GrantResource::Runs, GrantResource::Flows] {
                for action in [GrantAction::Create, GrantAction::Edit, GrantAction::Delete] {
                    grants.push(grant(action, resource));
                }
            }
            grants.push(grant(GrantAction::Approve, GrantResource::Runs));
            grants
        }
    }
}

#[cfg(test)]
#[path = "grant_presets_tests.rs"]
mod tests;
