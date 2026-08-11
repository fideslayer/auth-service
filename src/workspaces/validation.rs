use reqwest::Client;

use crate::{
    auth::AuthenticatedPrincipal,
    authorization::openfga,
    config::Settings,
    error::ServiceError,
    workspaces::{CreateWorkspaceInput, DynWorkspaceRepository},
};

fn openfga_configuration(settings: &Settings) -> Result<(&str, &str, &str), ServiceError> {
    match (
        settings.openfga_api_url.as_deref(),
        settings.openfga_store_id.as_deref(),
        settings.openfga_authorization_model_id.as_deref(),
    ) {
        (Some(api_url), Some(store_id), Some(model_id)) => Ok((api_url, store_id, model_id)),
        _ => Err(ServiceError::Configuration(
            "OpenFGA is required for workspace provisioning".into(),
        )),
    }
}

pub(crate) async fn ensure_workspace_membership(
    client: &Client,
    settings: &Settings,
    repository: &DynWorkspaceRepository,
    principal: &mut AuthenticatedPrincipal,
) -> Result<(), ServiceError> {
    let (api_url, store_id, model_id) = openfga_configuration(settings)?;
    let workspace_ids =
        openfga::list_workspace_objects(client, api_url, store_id, model_id, &principal.user_id)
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
            api_url,
            store_id,
            model_id,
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
