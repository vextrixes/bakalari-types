use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
#[cfg_attr(feature = "OpenAPI", derive(utoipa::ToSchema))]
#[serde(rename_all = "PascalCase")]
pub struct StudentInfo {
    pub id: String,
    pub name: String,
    pub is_adult: bool,
    pub registration_number: i64,
    pub abbrev: Option<String>,
}
