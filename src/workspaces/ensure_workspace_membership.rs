use reqwest::Client;

use crate::{
    auth::AuthenticatedPrincipal,
    authorization::openfga,
    config::Settings,
    error::ServiceError,
    workspaces::{
        openfga_configuration::OpenFgaConfiguration, CreateWorkspaceInput, DynWorkspaceRepository,
    },
};

pub(crate) async fn ensure_workspace_membership(
    client: &Client,
    settings: &Settings,
    repository: &DynWorkspaceRepository,
    principal: &mut AuthenticatedPrincipal,
) -> Result<(), ServiceError> {
    let openfga = OpenFgaConfiguration::from_settings(settings)?;
    let workspace_ids = openfga::list_workspace_objects(
        client,
        openfga.api_url,
        openfga.store_id,
        openfga.authorization_model_id,
        &principal.user_id,
    )
    .await?;

    if workspace_ids.is_empty() {
        let provisioned = repository
            .provision_default_workspace(CreateWorkspaceInput {
                name: "My workspace".into(),
                created_by: principal.user_id.clone(),
            })
            .await?;
        openfga::write_workspace_relation(
            client,
            openfga.api_url,
            openfga.store_id,
            openfga.authorization_model_id,
            &principal.user_id,
            "owner",
            &provisioned.workspace.id,
        )
        .await?;
        principal.workspace_ids = vec![provisioned.workspace.id];
    } else {
        principal.workspace_ids = workspace_ids;
    }

    Ok(())
}
