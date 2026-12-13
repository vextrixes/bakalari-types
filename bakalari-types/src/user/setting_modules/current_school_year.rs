use chrono::{DateTime, FixedOffset};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
#[cfg_attr(feature = "OpenAPI", derive(utoipa::ToSchema))]
#[serde(rename_all = "PascalCase")]
pub struct CurrentSchoolYear {
    pub id: String,
    pub name: String,
    #[cfg_attr(feature = "OpenAPI", schema(value_type = String, format = DateTime))]
    pub effective_start_date: DateTime<FixedOffset>,
    #[cfg_attr(feature = "OpenAPI", schema(value_type = String, format = DateTime))]
    pub effective_end_date: DateTime<FixedOffset>,
}
