use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[cfg_attr(feature = "OpenAPI", derive(utoipa::ToSchema))]
#[serde(rename = "PascalCase")]
pub enum MarkCalculationType {
    #[default]
    CalculateMarks,
    CalculateMarksWithMinus,
    NoCalculation,
}
