use crate::marking::{MarkCalculationType, MarkingType};
use chrono::{DateTime, FixedOffset};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
#[cfg_attr(feature = "OpenAPI", derive(utoipa::ToSchema))]
#[serde(rename_all = "PascalCase")]
pub struct HeaderDefinitions {
    pub header_definitions: Vec<HeaderDefinition>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
#[cfg_attr(feature = "OpenAPI", derive(utoipa::ToSchema))]
#[serde(rename_all = "PascalCase")]
pub struct HeaderDefinition {
    pub theme: String,
    pub caption: String,
    pub marking_type: MarkingType,
    pub mark_calculation_type: MarkCalculationType,
    pub id: Option<String>,
    pub color: Option<String>,
    pub order: Option<i64>,
    #[cfg_attr(feature = "OpenAPI", schema(value_type = String, format = DateTime))]
    pub mark_date: Option<DateTime<FixedOffset>>,
    #[cfg_attr(feature = "OpenAPI", schema(value_type = String, format = DateTime))]
    pub publish_date: Option<DateTime<FixedOffset>>,
    pub points_max: Option<i64>,
    pub mark_weight_id: Option<String>,
    pub mark_calculation_boundaries: Option<Vec<i64>>,
}
