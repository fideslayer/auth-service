//! Enums that document the accepted values of a grant request in the `OpenAPI` contract.
//! The request fields stay `String`, so a bad value still gets the 400 from `models.rs`.
//! `Deserialize` only keeps the variants in use; nothing deserializes them.

use serde::Deserialize;
use utoipa::ToSchema;

#[derive(Debug, Deserialize, ToSchema)]
#[serde(rename_all = "snake_case")]
pub(crate) enum PrincipalKindName {
    Person,
    Agent,
    Key,
}

#[derive(Debug, Deserialize, ToSchema)]
#[serde(rename_all = "snake_case")]
pub(crate) enum ActionName {
    View,
    Create,
    Edit,
    Delete,
    Approve,
}

#[derive(Debug, Deserialize, ToSchema)]
#[serde(rename_all = "snake_case")]
pub(crate) enum ResourceTypeName {
    Runs,
    Flows,
    Systems,
    Reports,
    Access,
}

#[derive(Debug, Deserialize, ToSchema)]
#[serde(rename_all = "snake_case")]
pub(crate) enum EnvironmentName {
    Production,
    Staging,
    Preview,
}
