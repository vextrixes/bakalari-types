use chrono::{DateTime, FixedOffset};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
#[cfg_attr(feature = "OpenAPI", derive(utoipa::ToSchema))]
#[serde(rename_all = "PascalCase")]
pub struct SchoolEventInterval {
    #[cfg_attr(feature = "OpenAPI", schema(value_type = String, format = DateTime))]
    pub event_begin: DateTime<FixedOffset>,
    #[cfg_attr(feature = "OpenAPI", schema(value_type = String, format = DateTime))]
    pub event_end: DateTime<FixedOffset>,
    pub all_day: bool,
    pub affected_hours: Vec<i64>,
}
