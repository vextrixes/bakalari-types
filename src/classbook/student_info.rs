use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema, Default)]
#[serde(rename_all = "PascalCase")]
pub struct StudentInfo {
    pub id: String,
    pub name: String,
    pub is_adult: bool,
    pub registration_number: i64,
    pub abbrev: Option<String>,
}
