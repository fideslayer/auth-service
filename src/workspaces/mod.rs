pub(crate) mod ensure_workspace_membership;
mod models;
pub(crate) mod openfga_configuration;
mod postgres;
mod repository;

#[cfg(test)]
mod in_memory;

pub use models::{
    CreateWorkspaceInput, CreateWorkspaceInvitationInput, ProvisionedWorkspace,
    UpdateWorkspaceInput, Workspace, WorkspaceInvitation, WorkspaceInvitationStatus,
    WorkspaceMembership, WorkspaceRole,
};
pub use postgres::PostgresWorkspaceRepository;
pub use repository::{DynWorkspaceRepository, WorkspaceRepository};

#[cfg(test)]
pub use in_memory::InMemoryWorkspaceRepository;

#[cfg(test)]
mod invitations_tests;
