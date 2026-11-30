use chrono::{DateTime, FixedOffset};
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema, Default)]
#[serde(rename_all = "PascalCase")]
pub struct SchoolEventInterval {
    #[schema(value_type = String, format = DateTime)]
    pub event_begin: DateTime<FixedOffset>,
    #[schema(value_type = String, format = DateTime)]
    pub event_end: DateTime<FixedOffset>,
    pub all_day: bool,
    pub affected_hours: Vec<i64>,
}
