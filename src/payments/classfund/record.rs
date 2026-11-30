use chrono::{DateTime, FixedOffset};
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema, Default)]
#[serde(rename_all = "PascalCase")]
pub struct Record {
    pub description: Option<String>,
    #[schema(value_type = String, format = DateTime)]
    pub date: DateTime<FixedOffset>,
    pub amount: f64,
}
