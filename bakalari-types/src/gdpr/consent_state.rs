use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Copy)]
#[cfg_attr(feature = "OpenAPI", derive(utoipa::ToSchema))]
#[serde(rename_all = "camelCase")]
pub enum ConsentState {
    Agreed,
    Cancelled,
    Disagreed,
    Expired,
    #[default]
    NewConsent,
    RevokeRequested,
    Revoked,
    Unknown,
}
