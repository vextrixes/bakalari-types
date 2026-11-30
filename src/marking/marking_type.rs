use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema, Default)]
#[serde(rename = "PascalCase")]
pub enum MarkingType {
    #[default]
    Mark,
    Percent,
    Points,
}
