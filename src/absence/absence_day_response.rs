use crate::absence::Absence;
use chrono::{DateTime, FixedOffset};
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema, Default)]
#[serde(rename_all = "PascalCase")]
pub struct AbsenceDayResponse {
    #[schema(value_type = String, format = DateTime)]
    pub date: DateTime<FixedOffset>,
    pub absences: Vec<Absence>,
}
