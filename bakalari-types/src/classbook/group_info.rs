use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
#[cfg_attr(feature = "OpenAPI", derive(utoipa::ToSchema))]
#[serde(rename_all = "PascalCase")]
pub struct GroupInfo {
    pub id: String,
    pub class_id: String,
    pub abbrev: Option<String>,
    pub name: Option<String>,
}
