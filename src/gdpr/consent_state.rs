use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub enum ConsentState {
    Agreed,
    Cancelled,
    Disagreed,
    Expired,
    NewConsent,
    RevokeRequested,
    Revoked,
    Unknown,
}
