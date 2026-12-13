use chrono::{DateTime, FixedOffset};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
#[cfg_attr(feature = "OpenAPI", derive(utoipa::ToSchema))]
#[serde(rename_all = "PascalCase")]
pub struct EventTime {
    pub whole_day: bool,
    #[cfg_attr(feature = "OpenAPI", schema(value_type = String, format = DateTime))]
    pub start_time: Option<DateTime<FixedOffset>>,
    #[cfg_attr(feature = "OpenAPI", schema(value_type = String, format = DateTime))]
    pub end_time: Option<DateTime<FixedOffset>>,
}
