use chrono::{DateTime, FixedOffset};
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema, Default)]
#[serde(rename_all = "PascalCase")]
pub struct PrescriptionRegulationLine {
    #[schema(value_type = String, format = DateTime)]
    pub due_date: DateTime<FixedOffset>,
    pub title: Option<String>,
    pub amount: f64,
}
