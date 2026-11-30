use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema, Default)]
#[serde(rename_all = "PascalCase")]
pub struct TimetableSettingsHourDefinition {
    pub id: i64,
    pub caption: String,
    pub start: i64,
    pub duration: i64,
    pub is_visible: bool,
}
