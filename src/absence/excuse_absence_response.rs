use crate::{absence::Record, timetable::Hour};
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema, Default)]
#[serde(rename_all = "PascalCase")]
pub struct ExcuseAbsenceResponse {
    pub absences: Vec<Record>,
    pub hours: Vec<Hour>,
}
