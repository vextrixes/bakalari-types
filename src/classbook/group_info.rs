use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema, Default)]
#[serde(rename_all = "PascalCase")]
pub struct GroupInfo {
    pub id: String,
    pub class_id: String,
    pub abbrev: Option<String>,
    pub name: Option<String>,
}
