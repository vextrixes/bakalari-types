use chrono::{DateTime, FixedOffset};
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema, Default)]
#[serde(rename_all = "PascalCase")]
pub struct FinalMark {
    #[schema(value_type = String, format = DateTime)]
    pub mark_date: DateTime<FixedOffset>,
    #[schema(value_type = String, format = DateTime)]
    pub edit_date: DateTime<FixedOffset>,
    pub mark_text: String,
    pub subject_id: String,
    pub id: String,
}
