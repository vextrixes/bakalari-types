use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema, Default)]
#[serde(rename_all = "PascalCase")]
pub struct TimetableSettingsDayDefinition {
    pub id: String,
    pub name: String,
    pub caption: String,
}
