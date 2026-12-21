use crate::{
    auth::{AuthenticatedPrincipal, CredentialType},
    error::ServiceError,
    workspaces::{invitations::normalize_email, CreateWorkspaceInput, DynWorkspaceRepository},
};
pub(crate) async fn active_workspace_ids(
    repository: &DynWorkspaceRepository,
    user_id: &str,
) -> Result<Vec<String>, ServiceError> {
    Ok(repository
        .list_user_workspaces(user_id)
        .await?
        .into_iter()
        .map(|w| w.id)
        .collect())
}
/// Claims pending invitations for a verified email. Returns the claimed workspace ids.
/// Unverified emails never claim.
pub(crate) async fn claim_verified_invitations(
    repository: &DynWorkspaceRepository,
    principal: &AuthenticatedPrincipal,
) -> Result<Vec<String>, ServiceError> {
    if !principal.email_verified {
        return Ok(Vec::new());
    }
    match principal.email.as_deref().and_then(normalize_email) {
        Some(email) => {
            repository
                .claim_invitations(&email, &principal.user_id)
                .await
        }
        None => Ok(Vec::new()),
    }
}

pub(crate) async fn ensure_workspace_membership(
    repository: &DynWorkspaceRepository,
    principal: &mut AuthenticatedPrincipal,
) -> Result<(), ServiceError> {
    // Claim before the default-workspace branch, so an invited new user does not get "My workspace".
    claim_verified_invitations(repository, principal).await?;
    let ids = active_workspace_ids(repository, &principal.user_id).await?;
    let delegated = if ids.is_empty() {
        repository
            .list_principal_workspaces(&principal.user_id)
            .await?
    } else {
        Vec::new()
    };
    if !delegated.is_empty() {
        // An agent or a key has no membership: its workspaces are the ones its rows name.
        principal.workspace_ids = delegated;
    } else if ids.is_empty() && principal.credential_type != Some(CredentialType::ApiToken) {
        let p = repository
            .provision_default_workspace(CreateWorkspaceInput {
                name: "My workspace".into(),
                created_by: principal.user_id.clone(),
            })
            .await?;
        principal.workspace_ids = vec![p.workspace.id];
    } else {
        principal.workspace_ids = ids;
    }
    // Tokens from an IdP without the custom claims carry no roles; the database is canonical.
    if principal.workspace_roles.is_empty() {
        for id in &principal.workspace_ids {
            if let Some(m) = repository.get_membership(id, &principal.user_id).await? {
                principal
                    .workspace_roles
                    .insert(id.clone(), m.role.as_str().to_string());
            }
        }
    }
    Ok(())
}
