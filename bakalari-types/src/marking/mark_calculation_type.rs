use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Copy)]
#[cfg_attr(feature = "OpenAPI", derive(utoipa::ToSchema))]
#[serde(rename_all = "PascalCase")]
pub enum MarkCalculationType {
    #[default]
    CalculateMarks,
    CalculateMarksWithMinus,
    NoCalculation,
}
