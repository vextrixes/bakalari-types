use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema, Default)]
#[serde(rename = "PascalCase")]
pub enum MarkCalculationType {
    #[default]
    CalculateMarks,
    CalculateMarksWithMinus,
    NoCalculation,
}
