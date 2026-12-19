use crate::authorization::{
    grants::{GrantAction, GrantResource},
    resource::Environment,
};

/// The stored and API names of grant actions, resource types and environments.
/// One place, so the database check constraints and the API agree.
pub(crate) const fn action_name(action: GrantAction) -> &'static str {
    match action {
        GrantAction::View => "view",
        GrantAction::Create => "create",
        GrantAction::Edit => "edit",
        GrantAction::Delete => "delete",
        GrantAction::Approve => "approve",
    }
}


pub(crate) const fn resource_name(resource: GrantResource) -> &'static str {
    match resource {
        GrantResource::Runs => "runs",
        GrantResource::Flows => "flows",
        GrantResource::Systems => "systems",
        GrantResource::Reports => "reports",
        GrantResource::Access => "access",
    }
}

pub(crate) const fn environment_name(environment: Environment) -> &'static str {
    match environment {
        Environment::Production => "production",
        Environment::Staging => "staging",
        Environment::Preview => "preview",
    }
}


#[cfg(test)]
#[path = "grant_names_tests.rs"]
mod tests;
