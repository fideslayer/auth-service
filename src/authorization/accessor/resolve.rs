use super::{Accessor, PersonAccess};
use crate::{
    authorization::grant_rules::{MemberAccess, PermissionsMode},
    error::ServiceError,
    workspaces::DynWorkspaceRepository,
};

async fn person(
    repository: &DynWorkspaceRepository,
    workspace: &str,
    user: &str,
) -> Result<Option<PersonAccess>, ServiceError> {
    let Some(membership) = repository.get_membership(workspace, user).await? else {
        return Ok(None);
    };
    let Some(access) = repository.get_member_access(workspace, user).await? else {
        return Ok(None);
    };
    let sole_member = access.mode == PermissionsMode::Custom
        && repository.count_memberships(workspace).await? == 1;
    Ok(Some(PersonAccess {
        membership,
        access,
        sole_member,
    }))
}

/// Finds the caller in a workspace. None means no access: not a member, not a
/// known agent of a member, and no key rows.
pub(crate) async fn resolve(
    repository: &DynWorkspaceRepository,
    workspace: &str,
    subject: &str,
) -> Result<Option<Accessor>, ServiceError> {
    if let Some(found) = person(repository, workspace, subject).await? {
        return Ok(Some(Accessor::Person(found)));
    }
    if let Some(agent) = repository.get_agent_access(workspace, subject).await? {
        let Some(owner) = person(repository, workspace, &agent.person_user_id).await? else {
            return Ok(None);
        };
        let grants = repository.get_agent_grants(workspace, subject).await?;
        return Ok(Some(Accessor::Agent {
            person: owner,
            access: MemberAccess {
                mode: agent.mode,
                grants,
            },
        }));
    }
    let grants = repository.get_key_grants(workspace, subject).await?;
    Ok((!grants.is_empty()).then_some(Accessor::Key {
        access: MemberAccess {
            mode: PermissionsMode::Custom,
            grants,
        },
    }))
}
