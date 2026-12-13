use chrono::{DateTime, FixedOffset};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
#[cfg_attr(feature = "OpenAPI", derive(utoipa::ToSchema))]
#[serde(rename_all = "PascalCase")]
pub struct Record {
    pub description: Option<String>,
    #[cfg_attr(feature = "OpenAPI", schema(value_type = String, format = DateTime))]
    pub date: DateTime<FixedOffset>,
    pub amount: f64,
}
