use crate::classbook::{DayType, Record};
use chrono::{DateTime, FixedOffset};
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema, Default)]
#[serde(rename_all = "PascalCase")]
pub struct Day {
    pub day_of_week: i64,
    pub day_description: Option<String>,
    pub day_type: DayType,
    pub hours: Vec<Record>,
    #[schema(value_type = String, format = DateTime)]
    pub date: DateTime<FixedOffset>,
}
