use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema, Default)]
#[serde(rename_all = "PascalCase")]
pub struct ConsentRights {
    pub can_agree: bool,
    pub can_disagree: bool,
    pub can_revoke_request: bool,
}
