use chrono::{DateTime, FixedOffset};
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema, Default)]
#[serde(rename_all = "PascalCase")]
pub struct CurrentSchoolYear {
    pub id: String,
    pub name: String,
    #[schema(value_type = String, format = DateTime)]
    pub effective_start_date: DateTime<FixedOffset>,
    #[schema(value_type = String, format = DateTime)]
    pub effective_end_date: DateTime<FixedOffset>,
}
