use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
#[cfg_attr(feature = "OpenAPI", derive(utoipa::ToSchema))]
#[serde(rename_all = "PascalCase")]
pub struct ConsentRights {
    pub can_agree: bool,
    pub can_disagree: bool,
    pub can_revoke_request: bool,
}
