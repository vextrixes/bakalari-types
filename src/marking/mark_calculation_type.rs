use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
#[serde(rename = "PascalCase")]
pub enum MarkCalculationType {
    CalculateMarks,
    CalculateMarksWithMinus,
    NoCalculation,
}
