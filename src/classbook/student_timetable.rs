use crate::classbook::TimetableHour;
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema, Default)]
#[serde(rename_all = "PascalCase")]
pub struct StudentTimetable {
    pub id: String,
    pub abbrev: Option<String>,
    pub name: String,
    pub hours: Vec<TimetableHour>,
}
