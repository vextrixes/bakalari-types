use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema, Default)]
#[serde(rename_all = "PascalCase")]
pub enum ChangeType {
    Absence,
    Added,
    Canceled,
    #[default]
    NoChange,
    Removed,
    RoomChanged,
    Substitution,
}
