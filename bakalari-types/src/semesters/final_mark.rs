use chrono::{DateTime, FixedOffset};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
#[cfg_attr(feature = "OpenAPI", derive(utoipa::ToSchema))]
#[serde(rename_all = "PascalCase")]
pub struct FinalMark {
    #[cfg_attr(feature = "OpenAPI", schema(value_type = String, format = DateTime))]
    pub mark_date: DateTime<FixedOffset>,
    #[cfg_attr(feature = "OpenAPI", schema(value_type = String, format = DateTime))]
    pub edit_date: DateTime<FixedOffset>,
    pub mark_text: String,
    pub subject_id: String,
    pub id: String,
}
