use crate::marking::MarkingType;
use chrono::{DateTime, FixedOffset};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
#[cfg_attr(feature = "OpenAPI", derive(utoipa::ToSchema))]
#[serde(rename_all = "PascalCase")]
pub struct Header {
    pub id: String,
    pub order: i64,
    pub points_max: i64,
    pub theme: String,
    pub caption: String,
    pub average_text: String,
    pub weight: i64,
    pub fill_mark_date: bool,
    pub fill_theme: bool,
    pub marking_type: MarkingType,
    pub color: String,
    pub mark_weight_name: String,
    #[cfg_attr(feature = "OpenAPI", schema(value_type = String, format = DateTime))]
    pub mark_date: Option<DateTime<FixedOffset>>,
    #[cfg_attr(feature = "OpenAPI", schema(value_type = String, format = DateTime))]
    pub publish_date: Option<DateTime<FixedOffset>>,
}
