use crate::timetable::{AssistanceAtom, Atom};
use chrono::{DateTime, FixedOffset};
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema, Default)]
#[serde(rename_all = "PascalCase")]
pub struct Day {
    pub atoms: Vec<Atom>,
    pub day_of_week: i64,
    #[schema(value_type = String, format = DateTime)]
    pub date: DateTime<FixedOffset>,
    pub day_description: String,
    #[schema(value_type = String, format = DateTime)]
    pub day_type: DateTime<FixedOffset>,
    pub assistance_atoms: Vec<AssistanceAtom>,
}
