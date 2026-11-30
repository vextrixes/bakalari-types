use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema, Default)]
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
