use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "PascalCase")]
pub enum DayType {
    Celebration,
    DirectorDay,
    Holiday,
    Undefined,
    Weekend,
    WorkDay,
}
