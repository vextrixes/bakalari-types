use chrono::{DateTime, FixedOffset};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
#[cfg_attr(feature = "OpenAPI", derive(utoipa::ToSchema))]
#[serde(rename_all = "PascalCase")]
pub struct PrescriptionDetailItem {
    #[cfg_attr(feature = "OpenAPI", schema(value_type = String, format = DateTime))]
    pub due_date: DateTime<FixedOffset>,
    pub title: Option<String>,
    pub amount: f64,
    #[cfg_attr(feature = "OpenAPI", schema(value_type = String, format = DateTime))]
    pub advance_notice_date: DateTime<FixedOffset>,
}
