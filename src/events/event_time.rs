use chrono::{DateTime, FixedOffset};
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema, Default)]
#[serde(rename_all = "PascalCase")]
pub struct EventTime {
    pub whole_day: bool,
    #[schema(value_type = String, format = DateTime)]
    pub start_time: Option<DateTime<FixedOffset>>,
    #[schema(value_type = String, format = DateTime)]
    pub end_time: Option<DateTime<FixedOffset>>,
}
